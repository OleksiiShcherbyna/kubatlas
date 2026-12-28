#!/usr/bin/env bash
# Makes dist/Kubatlas.app and a disk image from a finished build.
# Usage: packaging/mac.sh [path of the program]
set -euo pipefail
cd "$(dirname "$0")/.."
program=${1:-target/release/kubatlas}
version=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
app=dist/Kubatlas.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$program" "$app/Contents/MacOS/kubatlas"
cp assets/kubatlas.icns "$app/Contents/Resources/"
cp LICENSE NOTICE "$app/Contents/Resources/"
sed "s/@VERSION@/$version/g" packaging/Info.plist > "$app/Contents/Info.plist"
# Signed for no one: without any signature Apple silicon refuses to start it.
codesign --force --sign - "$app"
stage=$(mktemp -d)
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
rm -f "dist/Kubatlas-$version-macos.dmg"
hdiutil create -quiet -volname Kubatlas -srcfolder "$stage" -format UDZO "dist/Kubatlas-$version-macos.dmg"
rm -rf "$stage"
