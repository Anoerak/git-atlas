#!/bin/bash
# Builds the release binary and installs it for the current user with its launcher entry and icon. No root needed. On an Omarchy desktop
# it also installs the widget of the desktop it runs on: the Omarchy shell's (shell/install.sh), Plasma's (shell/plasma/install.sh) or
# GNOME Shell's (shell/gnome/install.sh), unless --no-shell is given. The Omarchy shell is restarted when its widget changed, as a running
# shell cannot load a changed widget otherwise; --no-restart leaves it running.
set -euo pipefail

shell=yes
shell_args=()
for arg in "$@"; do
  case $arg in
    --no-shell) shell=no ;;
    --no-restart) shell_args+=(--no-restart) ;;
    *) echo "usage: install-user.sh [--no-shell] [--no-restart]" >&2; exit 2 ;;
  esac
done

here="$(cd "$(dirname "$0")/.." && pwd)"
cd "$here"
GIT_ATLAS_COMMIT="$(bash packaging/build-commit.sh)" cargo build --release -p atlas-gtk

data="${XDG_DATA_HOME:-$HOME/.local/share}"
bin="$HOME/.local/bin"
apps="$data/applications"
icons="$data/icons/hicolor/scalable/apps"
services="$data/dbus-1/services"
mkdir -p "$bin" "$apps" "$icons" "$services"

install -m 755 target/release/git-atlas "$bin/git-atlas"
# The translations, where the program looks for them: share/locale beside the folder of the binary. Without the gettext tools the app
# stays in English.
if command -v msgfmt >/dev/null; then
  bash tools/i18n.sh build "$data/locale"
else
  echo "msgfmt not found: install the gettext tools to get the translations." >&2
fi
install -m 644 data/dev.gitatlas.GitAtlas.svg "$icons/dev.gitatlas.GitAtlas.svg"
# The tray icon turns to this one while something needs the user.
install -m 644 data/dev.gitatlas.GitAtlas-attention.svg "$icons/dev.gitatlas.GitAtlas-attention.svg"
# A one colour icon for panels that recolour it (the GNOME and Plasma widgets).
mkdir -p "$data/icons/hicolor/symbolic/apps"
install -m 644 data/dev.gitatlas.GitAtlas-symbolic.svg "$data/icons/hicolor/symbolic/apps/dev.gitatlas.GitAtlas-symbolic.svg"
# A launcher may start with a short PATH, so the entry names the binary by its full path.
sed "s#^Exec=.*#Exec=$bin/git-atlas %U#" data/dev.gitatlas.GitAtlas.desktop > "$apps/dev.gitatlas.GitAtlas.desktop"

# The session bus starts the app for a launcher click or an action sent to it (the bar widget's), as the entry says it may. It starts
# without a window; the click that follows opens one.
sed "s#^Exec=git-atlas#Exec=$bin/git-atlas#" data/dev.gitatlas.GitAtlas.service > "$services/dev.gitatlas.GitAtlas.service"

if command -v update-desktop-database >/dev/null; then update-desktop-database "$apps"; fi
if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -q -t "$data/icons/hicolor" || true; fi
echo "Installed Git Atlas. Find it in the launcher."
# A Git Atlas that was running keeps its old code in memory; since it can see that its file was replaced, it handles that itself.
if pgrep -x git-atlas > /dev/null; then
  echo "A running Git Atlas starts the new version within a minute when no window is open; with a window open it shows a Restart button."
fi

if [ "$shell" = yes ]; then
  desktop=":${XDG_CURRENT_DESKTOP:-}:"
  if command -v omarchy >/dev/null && [ -d "${OMARCHY_PATH:-/usr/share/omarchy}/shell" ]; then
    bash shell/install.sh "${shell_args[@]}"
  elif [[ $desktop == *:KDE:* ]] && command -v kpackagetool6 >/dev/null; then
    bash shell/plasma/install.sh
  elif [[ $desktop == *:GNOME:* ]]; then
    bash shell/gnome/install.sh
  fi
fi
