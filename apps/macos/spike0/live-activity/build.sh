#!/bin/zsh
# Builds Spike0.app (app plus widget extension), signs it ad hoc and installs it in ~/Applications.
# The app must live in an installed location and be registered with LaunchServices, or the request fails with
# unsupportedTarget. The extension needs the sandbox entitlement, or chronod refuses to run it.
set -e
cd "$(dirname "$0")"
OUT=${1:-/tmp/spike0-build}
APP=$OUT/Spike0.app
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/PlugIns/Spike0Widgets.appex/Contents/MacOS"
swiftc -target arm64-apple-macos27.3 -o "$APP/Contents/MacOS/spike0" attributes.swift main.swift
swiftc -parse-as-library -application-extension -target arm64-apple-macos27.3 -o "$APP/Contents/PlugIns/Spike0Widgets.appex/Contents/MacOS/spike0widgets" attributes.swift widget.swift -framework WidgetKit -framework SwiftUI -Xlinker -e -Xlinker _NSExtensionMain
cp Info.plist "$APP/Contents/Info.plist"
cp widget-Info.plist "$APP/Contents/PlugIns/Spike0Widgets.appex/Contents/Info.plist"
codesign --force --sign - --entitlements widget.entitlements "$APP/Contents/PlugIns/Spike0Widgets.appex"
codesign --force --sign - "$APP"
rm -rf ~/Applications/Spike0.app; mkdir -p ~/Applications; cp -R "$APP" ~/Applications/Spike0.app
/System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/LaunchServices.framework/Versions/A/Support/lsregister -f -R ~/Applications/Spike0.app
echo installed
