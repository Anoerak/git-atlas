#!/bin/bash
# Puts the Git Atlas plugin where the Omarchy shell looks for plugins: a copy of the plugin without its tests, so that the app works
# without this folder; or, with --link, a link to this folder, so that an edit of the source is an edit of the plugin.
# The first time, it also puts the widget on the bar, next to the clock. Run again, it updates the plugin and leaves the bar as the
# user made it. --no-bar never touches the bar.
set -eu
mode=copy
bar=yes
for arg in "$@"; do
  case $arg in
    --link) mode=link ;;
    --no-bar) bar=no ;;
    *) echo "usage: install.sh [--link] [--no-bar]" >&2; exit 2 ;;
  esac
done
here=$(cd "$(dirname "$0")" && pwd)
source_dir=$here/anoerak.git-atlas
plugins=${XDG_CONFIG_HOME:-$HOME/.config}/omarchy/plugins
target=$plugins/anoerak.git-atlas
marker=.installed-by-git-atlas

omarchy plugin validate "$source_dir"
mkdir -p "$plugins"

fresh=no
if [ -L "$target" ]; then
  rm "$target"
elif [ -e "$target" ]; then
  # Only a folder this script made is replaced; anything else is the user's.
  [ -f "$target/$marker" ] || { echo "$target exists and was not made by this script; leaving it alone." >&2; exit 1; }
  rm -r "$target"
else
  fresh=yes
fi

if [ "$mode" = link ]; then
  ln -s "$source_dir" "$target"
  echo "Linked $target"
else
  mkdir "$target"
  tar -C "$source_dir" --exclude=./tests -cf - . | tar -C "$target" -xf -
  : > "$target/$marker"
  echo "Installed the shell widget in $target"
fi

if [ "$fresh" = yes ] && [ "$bar" = yes ]; then
  omarchy bar put anoerak.git-atlas --section centerEnd
  echo "Put the widget on the bar, next to the clock."
else
  echo "The bar is as it was. To put the widget on it: omarchy bar put anoerak.git-atlas --section centerEnd"
fi

# A running shell keeps the plugin it loaded, so an update shows only once the shell is asked to load the folder again.
if [ "$fresh" = no ] && command -v omarchy-shell > /dev/null; then
  if timeout 10 omarchy-shell shell reloadPlugins > /dev/null 2>&1; then
    echo "Asked the shell to reload its plugins."
  else
    echo "The shell did not answer. If the widget still looks old: omarchy-restart-shell"
  fi
fi
