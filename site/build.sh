#!/usr/bin/env bash
# Builds the demo site into the folder given (default: _site at the root of the repository).
#
# The card is not copied: model.js and icons.js are the very files the Linux widgets share, and the feed is the made-up one of their tests,
# so the demo cannot drift from the widgets. Open the result through a web server, not from the disk, because the page fetches its files:
#
#   bash site/build.sh && python3 -m http.server -d _site 8000
#
# The Downloads page is written from the releases of the repository, which the build reads from GitHub (set RELEASES_JSON to a file
# holding that list to work offline). A build that cannot read them fails, so a stale or empty list is never published.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
out=${1:-"$root/_site"}
shell="$root/apps/linux/shell/anoerak.git-atlas"

rm -rf "$out"
mkdir -p "$out/images"
cp "$here/index.html" "$here/style.css" "$here/demo.js" "$out/"
cp "$shell/Model.js" "$out/model.js"
cp "$shell/Icons.js" "$out/icons.js"
# The clock of the feed is pinned (two hours after the newest date written into it), so that a build with no change to the site gives
# the same feed.json and the Pages workflow has nothing to commit. The demo takes the time from the feed, so it never looks old.
ATLAS_SAMPLE_NOW=1798027200 python3 -I "$shell/tests/offscreen/sample_feed.py" > "$out/feed.json"
cp "$root/apps/vscode/media/icon.png" "$out/icon.png"
cp -r "$root/docs/images/plasma" "$root/docs/images/omarchy" "$root/docs/images/macos" "$out/images/"
node "$here/downloads_build.mjs" "$out/downloads.html"
# Pages would otherwise run the folder through Jekyll.
touch "$out/.nojekyll"
echo "Built $out"
