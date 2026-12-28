#!/bin/sh
set -eu

exe=$1
shift

if [ "${CARGO_BIN_NAME:-}" != "another-reader-gpui" ]; then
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
