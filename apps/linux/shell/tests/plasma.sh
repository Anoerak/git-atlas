#!/bin/bash
# Loads the Plasma widget under qml6 with stand-ins for the Plasma modules and prints what it asks for. Usage: plasma.sh PACKAGE_FOLDER FEED_JSON_FILE
# The attached `Plasmoid.*` lines of main.qml are left out: the stand-ins cannot provide an attached type.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
pkg=${1:?a built plasma package}
feed=${2:?a feed file}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -r "$pkg" "$work/pkg"
python3 -I - "$work/pkg/contents/ui/main.qml" << 'PY'
import re, sys
p = sys.argv[1]
s = open(p).read()
s = re.sub(r"^  Plasmoid\.icon:.*\n", "", s, flags=re.M)
s = re.sub(r"^  readonly property bool vertical:.*\n", "  readonly property bool vertical: false\n", s, flags=re.M)
s = re.sub(r"^  Plasmoid\.status:.*\n(    :.*\n)?", "", s, flags=re.M)
assert "Plasmoid." not in s
open(p, "w").write(s)
PY
python3 -I - "$here/plasma_harness.qml.tpl" "$work" "$feed" << 'PY'
import sys
template, work, feed = sys.argv[1:]
text = open(template).read().replace("__PKG__", work + "/pkg").replace("__FEED__", open(feed).read().strip())
open(work + "/harness.qml", "w").write(text)
PY
# console.log is debug level in Qt 6, and some builds (Fedora) hide it: the harness prints its results with it.
QT_FORCE_STDERR_LOGGING=1 QT_LOGGING_RULES="qml.debug=true" QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_QPA_PLATFORMTHEME= QT_STYLE_OVERRIDE= timeout 60 qml6 -I "$here/plasma_stubs" "$work/harness.qml" 2>&1
