#!/bin/bash
# Builds the release binary and installs it for the current user with its launcher entry and icon. No root needed.
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
cd "$here"
cargo build --release -p atlas-gtk

data="${XDG_DATA_HOME:-$HOME/.local/share}"
bin="$HOME/.local/bin"
apps="$data/applications"
icons="$data/icons/hicolor/scalable/apps"
services="$data/dbus-1/services"
mkdir -p "$bin" "$apps" "$icons" "$services"

install -m 755 target/release/git-atlas "$bin/git-atlas"
install -m 644 data/dev.gitatlas.GitAtlas.svg "$icons/dev.gitatlas.GitAtlas.svg"
# A launcher may start with a short PATH, so the entry names the binary by its full path.
sed "s#^Exec=.*#Exec=$bin/git-atlas#" data/dev.gitatlas.GitAtlas.desktop > "$apps/dev.gitatlas.GitAtlas.desktop"

# The session bus starts the app for a launcher click or an action sent to it (the bar widget's), as the entry says it may. It starts
# without a window; the click that follows opens one.
sed "s#^Exec=git-atlas#Exec=$bin/git-atlas#" data/dev.gitatlas.GitAtlas.service > "$services/dev.gitatlas.GitAtlas.service"

if command -v update-desktop-database >/dev/null; then update-desktop-database "$apps"; fi
if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -q -t "$data/icons/hicolor" || true; fi
echo "Installed Git Atlas. Find it in the launcher."
