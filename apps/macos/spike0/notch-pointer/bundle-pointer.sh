#!/bin/zsh
# Builds PointerSpike.app (the pointer panel as an accessory app, ad hoc signed) into the folder given, default /tmp/pointer-spike.
set -e
cd "$(dirname "$0")"
APP=${1:-/tmp/pointer-spike}/PointerSpike.app
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS"
swiftc -target arm64-apple-macos27.0 -o "$APP/Contents/MacOS/pointer-panel" pointer-panel.swift
cp pointer-Info.plist "$APP/Contents/Info.plist"
codesign --force --sign - "$APP"
echo "$APP"
