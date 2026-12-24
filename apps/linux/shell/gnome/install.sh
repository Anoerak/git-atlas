#!/bin/bash
# Installs the GNOME Shell extension for the user. GNOME finds a new extension when the session starts, so the first time it is
# enabled after a log out and in; an update is picked up by turning the extension off and on.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
uuid=git-atlas@gitatlas.dev
folder=${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions
dest=$folder/$uuid
marker=.installed-by-git-atlas
updated=no
if [ -e "$dest" ]; then
  updated=yes
  [ -f "$dest/$marker" ] || { echo "$dest exists and was not made by this script; leaving it alone." >&2; exit 1; }
  rm -r "$dest"
fi
mkdir -p "$folder"
bash "$here/../build.sh" gnome "$dest"
: > "$dest/$marker"
if [ "$updated" = yes ]; then
  # GNOME Shell loads the code of an extension once per session, so turning it off and on does not bring the new files in.
  echo "Updated the Git Atlas extension. GNOME Shell runs the new version after you log out and in."
elif command -v gnome-extensions > /dev/null && gnome-extensions list 2> /dev/null | grep -qx "$uuid"; then
  gnome-extensions enable "$uuid" && echo "Installed and enabled the Git Atlas extension."
else
  echo "Installed the Git Atlas extension. GNOME has not seen it yet: log out and in, then run: gnome-extensions enable $uuid"
fi
