#!/bin/bash
# Builds Git Atlas in Release and installs it in ~/Applications, where the system allows Live Activities.
# Also packs dist/GitAtlas-<version>-beta.<build>.zip. DEVELOPMENT_TEAM=<team id> if the project has no team set. Quit a running Git Atlas first.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
out="${TMPDIR:-/tmp}/git-atlas-build"
args=(-project "$here/App/GitAtlas.xcodeproj" -scheme GitAtlas -configuration Release SYMROOT="$out/sym" OBJROOT="$out/obj" -allowProvisioningUpdates)
[ -n "${DEVELOPMENT_TEAM:-}" ] && args+=(DEVELOPMENT_TEAM="$DEVELOPMENT_TEAM")
# The About window and bug reports name the commit of a build made from a checkout.
if commit="$(git -C "$here" rev-parse --short=12 HEAD 2>/dev/null)"; then
  [ -n "$(git -C "$here" status --porcelain 2>/dev/null)" ] && commit="$commit-dirty"
  args+=(GIT_ATLAS_COMMIT="$commit")
fi
xcodebuild "${args[@]}" build | tail -3
version="$(defaults read "$out/sym/Release/GitAtlas.app/Contents/Info" CFBundleShortVersionString)"
build="$(defaults read "$out/sym/Release/GitAtlas.app/Contents/Info" CFBundleVersion)"
mkdir -p "$here/dist"
ditto -c -k --keepParent "$out/sym/Release/GitAtlas.app" "$here/dist/GitAtlas-$version-beta.$build.zip"
echo "Packed $here/dist/GitAtlas-$version-beta.$build.zip"
if pgrep -f "$HOME/Applications/GitAtlas.app/Contents/MacOS/GitAtlas" > /dev/null; then
  echo "Git Atlas is running from ~/Applications, so it was not replaced. Quit it, then run:"
  echo "  $here/tools/install-app.sh $out/sym/Release/GitAtlas.app"
  exit 0
fi
"$here/tools/install-app.sh" "$out/sym/Release/GitAtlas.app"
