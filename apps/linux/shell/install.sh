#!/bin/bash
# Puts the Git Atlas plugin where the Omarchy shell looks for plugins: a copy of the plugin without its tests, so that the app works
# without this folder; or, with --link, a link to this folder, so that an edit of the source is an edit of the plugin.
# The first time, it also puts the widget on the bar, next to the clock. Run again, it updates the files that differ, leaves the bar as
# the user made it, and, when it changed a plugin the shell already runs, restarts the shell: a running shell keeps the QML files it
# loaded (its own reload cannot refresh a file that another file imports, tried with Quickshell 0.3.2), so only a new shell shows the
# update. Nothing changed, nothing restarted. --no-bar never touches the bar; --no-restart never restarts the shell.
set -eu
mode=copy
bar=yes
restart=yes
for arg in "$@"; do
  case $arg in
    --link) mode=link ;;
    --no-bar) bar=no ;;
    --no-restart) restart=no ;;
    *) echo "usage: install.sh [--link] [--no-bar] [--no-restart]" >&2; exit 2 ;;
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
changed=no
if [ -L "$target" ]; then
  rm "$target"
  changed=yes
elif [ -e "$target" ]; then
  # Only a folder this script made is replaced; anything else is the user's.
  [ -f "$target/$marker" ] || { echo "$target exists and was not made by this script; leaving it alone." >&2; exit 1; }
  if [ "$mode" = link ]; then
    rm -r "$target"
    changed=yes
  fi
else
  fresh=yes
fi

if [ "$mode" = link ]; then
  ln -s "$source_dir" "$target"
  echo "Linked $target"
else
  # In place, file by file: the folder is never missing or half there while the shell watches it, a file that did not change is not
  # touched, and what changed is known, which decides below whether the shell must restart.
  mkdir -p "$target"
  while IFS= read -r -d '' rel; do
    rel=${rel#./}
    if [ ! -f "$target/$rel" ] || ! cmp -s "$source_dir/$rel" "$target/$rel"; then
      mkdir -p "$(dirname "$target/$rel")"
      cp "$source_dir/$rel" "$target/$rel.part"
      mv -f "$target/$rel.part" "$target/$rel"
      changed=yes
    fi
  done < <(cd "$source_dir" && find . -path ./tests -prune -o -type f -print0)
  while IFS= read -r -d '' rel; do
    rel=${rel#./}
    [ "$rel" != "$marker" ] || continue
    if [ ! -f "$source_dir/$rel" ]; then
      rm -f "$target/$rel"
      changed=yes
    fi
  done < <(cd "$target" && find . -type f -print0)
  find "$target" -mindepth 1 -type d -empty -delete
  : > "$target/$marker"
  if [ "$fresh" = yes ]; then echo "Installed the shell widget in $target"
  elif [ "$changed" = yes ]; then echo "Updated the shell widget in $target"
  else echo "The shell widget in $target is up to date."; fi
fi

if [ "$fresh" = yes ] && [ "$bar" = yes ]; then
  omarchy bar put anoerak.git-atlas --section centerEnd
  echo "Put the widget on the bar, next to the clock."
else
  echo "The bar is as it was. To put the widget on it: omarchy bar put anoerak.git-atlas --section centerEnd"
fi

# A shell that already runs the plugin has to be restarted to show a change to it. Omarchy's own restart holds a still of the screen
# while the bar and wallpaper swap, and leaves a locked session alone.
if [ "$fresh" = no ] && [ "$changed" = yes ]; then
  if [ "$mode" = link ]; then
    echo "Linked: after an edit, restart the shell to see it: omarchy-restart-shell"
  elif [ "$restart" = no ]; then
    echo "The running shell still shows the old widget. Restart it to load the new one: omarchy-restart-shell"
  elif ! command -v omarchy-restart-shell > /dev/null || ! OMARCHY_PATH=${OMARCHY_PATH:-/usr/share/omarchy} timeout 5 omarchy-shell shell ping > /dev/null 2>&1; then
    echo "The Omarchy shell is not running here; it loads the new widget when it starts. If it is running: omarchy-restart-shell"
  else
    echo "Restarting the Omarchy shell so that it loads the new widget."
    if omarchy-restart-shell; then
      echo "The shell is back with the new widget."
    else
      echo "The shell did not restart. Run it yourself: omarchy-restart-shell"
    fi
  fi
fi
