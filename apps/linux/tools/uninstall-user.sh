#!/bin/bash
# Removes what install-user.sh put in the home folder: the binary, the launcher entry, the icons, the translations and the Plasma and
# GNOME widgets. The settings (~/.config/git-atlas) and the saved state (~/.local/state/git-atlas) stay, since the packaged app reads the
# same files. Run it once the app is installed from a package: ~/.local/bin comes first in PATH, so the copy there would hide the package's.
set -euo pipefail

data="${XDG_DATA_HOME:-$HOME/.local/share}"
removed=0
drop() {
  if [[ -e $1 || -L $1 ]]; then rm -rf -- "$1"; removed=$((removed + 1)); fi
}

drop "$HOME/.local/bin/git-atlas"
drop "$data/applications/dev.gitatlas.GitAtlas.desktop"
drop "$data/dbus-1/services/dev.gitatlas.GitAtlas.service"
drop "$data/icons/hicolor/scalable/apps/dev.gitatlas.GitAtlas.svg"
drop "$data/icons/hicolor/scalable/apps/dev.gitatlas.GitAtlas-attention.svg"
drop "$data/icons/hicolor/symbolic/apps/dev.gitatlas.GitAtlas-symbolic.svg"
drop "$data/plasma/plasmoids/dev.gitatlas.widget"
drop "$data/gnome-shell/extensions/git-atlas@gitatlas.dev"
for mo in "$data"/locale/*/LC_MESSAGES/git-atlas.mo; do drop "$mo"; done

if command -v update-desktop-database > /dev/null; then update-desktop-database "$data/applications" 2> /dev/null || true; fi
if command -v gtk-update-icon-cache > /dev/null; then gtk-update-icon-cache -q -t "$data/icons/hicolor" 2> /dev/null || true; fi
echo "Removed $removed item(s) of the user install. Settings and state were kept."
