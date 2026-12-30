#!/bin/bash
# Makes a folder of a widget that is ready to install, with the logic of the widget (anoerak.git-atlas/Model.js, the one the Omarchy
# card runs) put where that shell looks for it. Usage: build.sh plasma|gnome OUTPUT_FOLDER
#   plasma  the plasmoid, with Model.js as it is, in contents/code, the icons of the Omarchy widget in contents/ui, and its catalogs in contents/locale
#   gnome   the extension, with Model.js made a module: its first line dropped and its names exported, and its catalogs in locale
# The catalogs are made from po/*.po with msgfmt; the Omarchy plugin reads its own JSON catalogs, which tools/shell_i18n.py json writes.
set -eu
target=${1:?plasma | gnome}
out=${2:?an output folder}
here=$(cd "$(dirname "$0")" && pwd)
model=$here/anoerak.git-atlas/Model.js
[ ! -e "$out" ] || { echo "$out exists" >&2; exit 1; }

# catalogs FOLDER DOMAIN: one FOLDER/<language>/LC_MESSAGES/DOMAIN.mo for each po/<language>.po, the layout both shells look in.
catalogs() {
  command -v msgfmt > /dev/null || { echo "msgfmt (gettext) is needed to make the catalogs" >&2; exit 1; }
  local po lang
  for po in "$here"/po/*.po; do
    lang=$(basename "$po" .po)
    mkdir -p "$1/$lang/LC_MESSAGES"
    msgfmt --check -o "$1/$lang/LC_MESSAGES/$2.mo" "$po"
  done
}
case $target in
  plasma)
    cp -r "$here/plasma/dev.gitatlas.widget" "$out"
    cp "$model" "$out/contents/code/Model.js"
    # The icons of the Omarchy widget, so that the panel draws the same ones.
    cp "$here/anoerak.git-atlas/Icon.qml" "$here/anoerak.git-atlas/Icons.js" "$out/contents/ui/"
    catalogs "$out/contents/locale" plasma_applet_dev.gitatlas.widget
    ;;
  gnome)
    cp -r "$here/gnome/git-atlas@gitatlas.dev" "$out"
    catalogs "$out/locale" git-atlas@gitatlas.dev
    python3 -I - "$model" "$out/model.js" << 'PY'
import re, sys
source, target = sys.argv[1:]
text = open(source).read()
lines = text.split("\n")
assert lines[0] == ".pragma library", "Model.js no longer starts with the pragma"
block = re.search(r"var exported = \{(.*?)\n\}", text, re.S)
assert block, "Model.js has no exported block"
names = re.findall(r"(\w+): \1\b", block.group(1))
assert names, "no names exported"
body = [line for line in lines[1:] if not line.startswith("if (typeof module")]
body.append("export { " + ", ".join(names) + " }")
open(target, "w").write("// Made from anoerak.git-atlas/Model.js by shell/build.sh; do not edit.\n" + "\n".join(body) + "\n")
PY
    ;;
  *) echo "unknown target $target" >&2; exit 2 ;;
esac
