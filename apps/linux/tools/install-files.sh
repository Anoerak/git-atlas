#!/bin/bash
# Puts what Git Atlas needs under DESTDIR/PREFIX, the way a package wants it. The Arch and Fedora recipes call it; it builds nothing
# and writes outside DESTDIR never. The licence is left to the recipe, as each distribution has its own place for it.
# Usage: install-files.sh DESTDIR PREFIX [BINARY]
#   BINARY defaults to release/git-atlas under CARGO_TARGET_DIR, or under target/.
# What it installs: the program, the launcher entry, the D-Bus service, the icons, the AppStream file, the translations, the Plasma and
# GNOME Shell widgets where those shells look for them, and the Omarchy widget with the command that puts it in the user's folder
# (Omarchy only loads plugins from there).
set -euo pipefail

dest=${1:?usage: install-files.sh DESTDIR PREFIX [BINARY]}
prefix=${2:?usage: install-files.sh DESTDIR PREFIX [BINARY]}
here="$(cd "$(dirname "$0")/.." && pwd)"
binary=${3:-${CARGO_TARGET_DIR:-$here/target}/release/git-atlas}
[ -x "$binary" ] || { echo "no program at $binary: build it first (cargo build --release -p atlas-gtk)" >&2; exit 1; }
cd "$here"

root=$dest$prefix
share=$root/share
id=dev.gitatlas.GitAtlas

install -Dm755 "$binary" "$root/bin/git-atlas"

install -Dm644 "data/$id.desktop" "$share/applications/$id.desktop"
# A D-Bus service names its program by full path.
mkdir -p "$share/dbus-1/services"
sed "s#^Exec=git-atlas#Exec=$prefix/bin/git-atlas#" "data/$id.service" > "$share/dbus-1/services/$id.service"
install -Dm644 "data/$id.metainfo.xml" "$share/metainfo/$id.metainfo.xml"

install -Dm644 "data/$id.svg" "$share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "data/$id-attention.svg" "$share/icons/hicolor/scalable/apps/$id-attention.svg"
install -Dm644 "data/$id-symbolic.svg" "$share/icons/hicolor/symbolic/apps/$id-symbolic.svg"

bash tools/i18n.sh build "$share/locale"

# The widgets of Plasma and GNOME Shell are made from the same logic as the Omarchy one (shell/build.sh).
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
bash shell/build.sh plasma "$work/dev.gitatlas.widget"
mkdir -p "$share/plasma/plasmoids"
cp -r "$work/dev.gitatlas.widget" "$share/plasma/plasmoids/dev.gitatlas.widget"
bash shell/build.sh gnome "$work/git-atlas@gitatlas.dev"
mkdir -p "$share/gnome-shell/extensions"
cp -r "$work/git-atlas@gitatlas.dev" "$share/gnome-shell/extensions/git-atlas@gitatlas.dev"

# The Omarchy widget: its installer and the plugin without its tests, side by side as the installer expects.
omarchy=$share/git-atlas/shell
mkdir -p "$omarchy"
install -m755 shell/install.sh "$omarchy/install.sh"
(cd shell && tar -c --exclude=anoerak.git-atlas/tests anoerak.git-atlas) | tar -x -C "$omarchy"
mkdir -p "$root/bin"
printf '#!/bin/sh\nexec bash %s/share/git-atlas/shell/install.sh "$@"\n' "$prefix" > "$root/bin/git-atlas-install-widget"
chmod 755 "$root/bin/git-atlas-install-widget"

# Nothing may be writable by others, whatever the umask of the build.
find "$dest" -type d -exec chmod 755 {} +
find "$dest" -type f ! -perm -u+x -exec chmod 644 {} +
