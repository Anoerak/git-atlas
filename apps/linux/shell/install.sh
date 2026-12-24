#!/bin/bash
# Puts the Git Atlas plugin where the Omarchy shell looks for plugins, as a link to this folder so that an update of the source is an
# update of the plugin. It does not touch the bar: the line that adds the widget to it is printed for you to run.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
source_dir=$here/anoerak.git-atlas
plugins=${XDG_CONFIG_HOME:-$HOME/.config}/omarchy/plugins
target=$plugins/anoerak.git-atlas

omarchy plugin validate "$source_dir"
mkdir -p "$plugins"
if [ -e "$target" ] && [ ! -L "$target" ]; then
  echo "$target exists and is not a link; leaving it alone." >&2
  exit 1
fi
ln -sfn "$source_dir" "$target"
echo "Linked $target"
echo "Put it on the bar, next to the clock:"
echo "  omarchy bar put anoerak.git-atlas --section centerEnd"
