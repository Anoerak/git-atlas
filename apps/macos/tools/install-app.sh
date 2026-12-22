#!/bin/bash
# Copies a built Git Atlas into ~/Applications and registers it. The system starts Live Activities only for an app installed in
# Applications, not for one run from Xcode's build folder, so open this copy when you want them.
# Usage: tools/install-app.sh <path to the built GitAtlas.app>
set -euo pipefail
app="${1:?give the path to the built GitAtlas.app}"
[ -d "$app/Contents/MacOS" ] || { echo "not an app: $app" >&2; exit 1; }
dest="$HOME/Applications/GitAtlas.app"
mkdir -p "$HOME/Applications"
rm -rf "$dest"
ditto "$app" "$dest"
/System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/LaunchServices.framework/Versions/A/Support/lsregister -f "$dest"
echo "Installed $dest. Quit any other Git Atlas, then open this copy."
