#!/bin/sh
set -eu

exe=$1
shift

# runner 不只启动应用：cargo test 等也会经由它执行别的可执行文件（测试二进制、
# workspace 里其它包的程序）。只把自己的主程序装包，其余原样执行。
# 不能用 CARGO_BIN_NAME 判断：cargo 调用 runner 时不传这个变量。
if [ "$(basename "$exe")" != "another-reader-gpui" ]; then
    exec "$exe" "$@"
fi

contents="$CARGO_MANIFEST_DIR/target/mac-app/又一个阅读器.app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
rm -f "$contents/MacOS/another-reader-gpui"
cp -c "$exe" "$contents/MacOS/another-reader-gpui" 2>/dev/null ||
    cp "$exe" "$contents/MacOS/another-reader-gpui"
cp "$CARGO_MANIFEST_DIR/resources/macos/Info.plist" "$contents/Info.plist"
cp "$CARGO_MANIFEST_DIR/../../assets/app-icon.icns" "$contents/Resources/app-icon.icns"

exec "$contents/MacOS/another-reader-gpui" "$@"
