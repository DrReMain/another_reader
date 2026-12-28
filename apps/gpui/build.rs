use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=../../assets/app-icon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = env::var("OUT_DIR").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let icon = Path::new(&manifest_dir).join("../../assets/app-icon.ico");
    let rc = Path::new(&out_dir).join("app.rc");
    fs::write(
        &rc,
        format!("1 ICON \"{}\"\n", icon.to_str().unwrap().replace('\\', "/")),
    )
    .unwrap();

    embed_resource::compile(&rc, embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
