//! 用系统自带的 `d3dcompiler_47.dll` 预编译 `gpui_renderer_d3d11` 的 HLSL 着色器。
//!
//! # 背景
//!
//! 在 Windows 上从 crates.io 构建 gpui 0.3.0 时，`gpui_renderer_d3d11` 的 build.rs 会调用
//! `fxc.exe` 把 `src/shaders.hlsl` 编译成 16 个 `.cso` 着色器对象，而 `fxc.exe` 通常只随
//! Windows SDK 安装。没有装 SDK 的机器可以：
//!
//! 1. 用本工具把 `.cso` 预先编译到一个目录（项目里是 `vendor/gpui-shaders-0.3.0/`）；
//! 2. 用环境变量 `GPUI_SHADERS_DIR` 指向该目录（已写在 `.cargo/config.toml` 的 `[env]` 里）。
//!
//! `fxc.exe` 本身只是 `d3dcompiler_47.dll` 中 `D3DCompile` 的命令行封装，而
//! `d3dcompiler_47.dll` 是每台 Windows 都自带的组件，所以这里直接通过 FFI 调用它，
//! 不需要安装任何 SDK。
//!
//! # 用法（在项目根目录）
//!
//! ```text
//! cargo run -p shader-precompile                  # 编译 vendor/gpui-shaders-0.3.0/shaders.hlsl 到同目录
//! cargo run -p shader-precompile -- <hlsl> <out>  # 指定输入与输出目录
//! ```
//!
//! 升级 gpui 版本后如果 `gpui_renderer_d3d11/src/shaders.hlsl` 有变化，把新文件拷到
//! `vendor/gpui-shaders-<版本>/` 再跑一遍即可。加 `--features debug`？不需要：用 `/O3`
//! 编译的字节码在 debug 构建里同样可用。

use std::ffi::{CString, c_char, c_void};
use std::fs;
use std::path::PathBuf;
use std::ptr;

type Hr = i32;
const S_OK: Hr = 0;

/// 与 fxc 的 `/T vs_4_1` 等参数一一对应：模块名列表与入口点后缀。
const SHADER_MODULES: [&str; 8] = [
    "quad",
    "opaque_quad",
    "shadow",
    "path_tile",
    "underline",
    "monochrome_sprite",
    "subpixel_sprite",
    "polychrome_sprite",
];

/// (入口点后缀, 编译目标档位后缀 / 输出文件后缀)
const SHADER_STAGES: [(&str, &str); 2] = [("vertex", "vs"), ("fragment", "ps")];

const D3DCOMPILE_OPTIMIZATION_LEVEL3: u32 = 1 << 15;

/// `ID3DBlob` 是最小的 COM 接口：只需要 vtable 里的 5 个方法。
#[repr(C)]
struct ID3DBlob {
    vtable: *const ID3DBlobVtable,
}

#[repr(C)]
struct ID3DBlobVtable {
    query_interface:
        unsafe extern "system" fn(*mut ID3DBlob, *const c_void, *mut *mut c_void) -> Hr,
    add_ref: unsafe extern "system" fn(*mut ID3DBlob) -> u32,
    release: unsafe extern "system" fn(*mut ID3DBlob) -> u32,
    get_buffer_pointer: unsafe extern "system" fn(*mut ID3DBlob) -> *mut c_void,
    get_buffer_size: unsafe extern "system" fn(*mut ID3DBlob) -> usize,
}

impl ID3DBlob {
    unsafe fn bytes(&self) -> &[u8] {
        unsafe {
            let vtable = &*self.vtable;
            let data = (vtable.get_buffer_pointer)(self as *const Self as *mut Self);
            let len = (vtable.get_buffer_size)(self as *const Self as *mut Self);
            if data.is_null() || len == 0 {
                &[]
            } else {
                std::slice::from_raw_parts(data as *const u8, len)
            }
        }
    }

    unsafe fn release(self_ptr: *mut ID3DBlob) {
        if !self_ptr.is_null() {
            unsafe {
                let vtable = &*(*self_ptr).vtable;
                (vtable.release)(self_ptr);
            }
        }
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(file_name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, proc_name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

/// `d3dcompiler_47.dll` 导出的 `D3DCompile`（与 fxc.exe 内部调用的是同一个函数）。
type D3DCompileFn = unsafe extern "system" fn(
    src_data: *const c_void,
    src_data_size: usize,
    source_name: *const c_char,
    defines: *const c_void,
    include: *mut c_void,
    entrypoint: *const c_char,
    target: *const c_char,
    flags1: u32,
    flags2: u32,
    code: *mut *mut ID3DBlob,
    error_msgs: *mut *mut ID3DBlob,
) -> Hr;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // tools/shader-precompile -> 项目根目录
    let project_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("找不到项目根目录");
    let default_dir = project_root.join("vendor").join("gpui-shaders-0.3.0");

    let mut args = std::env::args().skip(1);
    let hlsl_path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| default_dir.join("shaders.hlsl"));
    let out_dir = args.next().map(PathBuf::from).unwrap_or(default_dir);

    let source =
        fs::read(&hlsl_path).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", hlsl_path.display()));
    fs::create_dir_all(&out_dir).unwrap_or_else(|e| panic!("创建 {} 失败: {e}", out_dir.display()));

    // 加载系统自带的 d3dcompiler_47.dll（位于 System32，LoadLibraryW 会按系统目录搜索）
    let module = unsafe { LoadLibraryW(wide("d3dcompiler_47.dll").as_ptr()) };
    assert!(!module.is_null(), "无法加载 d3dcompiler_47.dll");
    let proc = unsafe { GetProcAddress(module, c"D3DCompile".as_ptr()) };
    assert!(!proc.is_null(), "d3dcompiler_47.dll 中没有 D3DCompile 导出");
    let d3d_compile: D3DCompileFn = unsafe { std::mem::transmute(proc) };

    let source_name = CString::new("shaders.hlsl").unwrap();
    let mut compiled = 0usize;

    for module_name in SHADER_MODULES {
        for (entry_suffix, profile_suffix) in SHADER_STAGES {
            let entry = CString::new(format!("{module_name}_{entry_suffix}")).unwrap();
            let target = CString::new(format!("{profile_suffix}_4_1")).unwrap();
            let file_name = format!("{module_name}_{profile_suffix}.cso");

            let mut code: *mut ID3DBlob = ptr::null_mut();
            let mut errors: *mut ID3DBlob = ptr::null_mut();

            let hr = unsafe {
                d3d_compile(
                    source.as_ptr() as *const c_void,
                    source.len(),
                    source_name.as_ptr(),
                    ptr::null(),
                    ptr::null_mut(),
                    entry.as_ptr(),
                    target.as_ptr(),
                    D3DCOMPILE_OPTIMIZATION_LEVEL3,
                    0,
                    &mut code,
                    &mut errors,
                )
            };

            if hr != S_OK {
                let message = if !errors.is_null() {
                    let bytes = unsafe { (&*errors).bytes().to_vec() };
                    String::from_utf8_lossy(&bytes).into_owned()
                } else {
                    format!("HRESULT 0x{hr:08X}")
                };
                unsafe {
                    ID3DBlob::release(errors);
                    ID3DBlob::release(code);
                }
                panic!("编译 {entry:?} ({target:?}) 失败:\n{message}");
            }

            let bytes = unsafe { (&*code).bytes().to_vec() };
            if !errors.is_null() {
                let message = unsafe { (&*errors).bytes().to_vec() };
                eprintln!(
                    "  warning: {}: {}",
                    file_name,
                    String::from_utf8_lossy(&message).trim()
                );
            }
            unsafe {
                ID3DBlob::release(errors);
                ID3DBlob::release(code);
            }

            fs::write(out_dir.join(&file_name), &bytes)
                .unwrap_or_else(|e| panic!("写入 {file_name} 失败: {e}"));
            println!("{file_name:32} {:>7} bytes", bytes.len());
            compiled += 1;
        }
    }

    unsafe {
        FreeLibrary(module);
    }
    println!("完成：{compiled} 个着色器对象已写入 {}", out_dir.display());
}
