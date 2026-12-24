#!/bin/bash
# Everything that can be checked about the shell widgets without a screen: the Omarchy plugin's logic under node, the kit's own validation,
# the offscreen runs of the card and the panel, and the Plasma and GNOME packages. What it cannot check is the real KeyboardPanel (it needs
# the user's bar) and Plasma and GNOME Shell themselves (see README.md).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
plugin=$here/anoerak.git-atlas

echo "== logic under node"
node --disable-warning=ExperimentalWarning --test "$plugin/tests"

echo "== the kit's validation"
omarchy plugin validate "$plugin"

echo "== the install script, in a folder of its own, with stand-ins for the omarchy and omarchy-shell commands"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin" "$work/home"
cat > "$work/bin/omarchy" << 'STUB'
#!/bin/sh
echo "$*" >> "$OMARCHY_LOG"
STUB
cat > "$work/bin/omarchy-shell" << 'STUB'
#!/bin/sh
echo "omarchy-shell $*" >> "$OMARCHY_LOG"
STUB
chmod +x "$work/bin/omarchy" "$work/bin/omarchy-shell"
export OMARCHY_LOG="$work/log" XDG_CONFIG_HOME="$work/home"
target=$work/home/omarchy/plugins/anoerak.git-atlas
PATH="$work/bin:$PATH" bash "$here/install.sh" > /dev/null
[ -f "$target/manifest.json" ] && [ -f "$target/Card.qml" ] && [ -f "$target/.installed-by-git-atlas" ] || { echo "the copy is missing files" >&2; exit 1; }
[ ! -e "$target/tests" ] || { echo "the copy has the tests" >&2; exit 1; }
grep -q "^bar put anoerak.git-atlas --section centerEnd" "$work/log" || { echo "the first install did not put the widget on the bar" >&2; exit 1; }
! grep -q "reloadPlugins" "$work/log" || { echo "a first install reloaded the plugins: the shell finds a new plugin by itself" >&2; exit 1; }
: > "$work/log"
PATH="$work/bin:$PATH" bash "$here/install.sh" > /dev/null
! grep -q "bar put" "$work/log" || { echo "an update touched the bar" >&2; exit 1; }
grep -q "^omarchy-shell shell reloadPlugins" "$work/log" || { echo "an update did not ask the shell to reload its plugins" >&2; exit 1; }
rm -r "$target"; mkdir "$target"
if PATH="$work/bin:$PATH" bash "$here/install.sh" > /dev/null 2>&1; then echo "it replaced a folder that is not its own" >&2; exit 1; fi
rm -r "$target"
PATH="$work/bin:$PATH" bash "$here/install.sh" --link --no-bar > /dev/null
[ -L "$target" ] || { echo "--link did not link" >&2; exit 1; }
! grep -q "bar put" "$work/log" || { echo "--no-bar touched the bar" >&2; exit 1; }
PATH="$work/bin:$PATH" bash "$here/install.sh" > /dev/null
[ -d "$target" ] && [ ! -L "$target" ] || { echo "a link was not replaced by a copy" >&2; exit 1; }
# No omarchy-shell command (or one that fails) must not fail the install.
rm "$work/bin/omarchy-shell"
PATH="$work/bin:$PATH" bash "$here/install.sh" > /dev/null || { echo "an update failed without omarchy-shell" >&2; exit 1; }
printf '#!/bin/sh\nexit 1\n' > "$work/bin/omarchy-shell"; chmod +x "$work/bin/omarchy-shell"
PATH="$work/bin:$PATH" bash "$here/install.sh" 2>&1 | grep -q "omarchy-restart-shell" || { echo "a shell that did not answer was not reported" >&2; exit 1; }
unset OMARCHY_LOG XDG_CONFIG_HOME
echo "install: ok"

echo "== the card's keys and commit box, offscreen"
"$plugin/tests/offscreen/run.sh" keys

echo "== the widget and its panel, offscreen"
"$plugin/tests/offscreen/run.sh" panel

echo "== the card with a long repository, branch and pull request title at fifteen widths, offscreen"
title=$(mktemp -d)
"$plugin/tests/offscreen/run.sh" title "$title/title.png"
rm -r "$title"

echo "== the tooltips of the rows and the pills, offscreen"
tips=$(mktemp -d)
"$plugin/tests/offscreen/run.sh" tips "$tips/tips.png"
rm -r "$tips"

echo "== the Plasma and GNOME install scripts, in folders of their own, with stand-ins for kpackagetool6 and gnome-extensions"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"
cat > "$work/bin/kpackagetool6" << 'STUB'
#!/bin/bash
echo "$*" >> "$KPT_LOG"
[ "$3" = "--show" ] && [ -z "${KPT_HAS:-}" ] && exit 1
exit 0
STUB
chmod +x "$work/bin/kpackagetool6"
export KPT_LOG=$work/kpt.log
PATH="$work/bin:$PATH" bash "$here/plasma/install.sh" > /dev/null
grep -q -- "--install" "$KPT_LOG" || { echo "the first Plasma install did not install" >&2; exit 1; }
KPT_HAS=1 PATH="$work/bin:$PATH" bash "$here/plasma/install.sh" > /dev/null
grep -q -- "--upgrade" "$KPT_LOG" || { echo "the second Plasma install did not upgrade" >&2; exit 1; }
export XDG_DATA_HOME=$work/data
ext=$XDG_DATA_HOME/gnome-shell/extensions/git-atlas@gitatlas.dev
bash "$here/gnome/install.sh" > /dev/null
[ -f "$ext/extension.js" ] && [ -f "$ext/model.js" ] && [ -f "$ext/.installed-by-git-atlas" ] || { echo "the GNOME install is incomplete" >&2; exit 1; }
echo "kept" > "$ext/extra-file"
bash "$here/gnome/install.sh" > /dev/null
[ ! -e "$ext/extra-file" ] && [ -f "$ext/extension.js" ] || { echo "a GNOME update did not replace the copy" >&2; exit 1; }
rm "$ext/.installed-by-git-atlas"
if bash "$here/gnome/install.sh" > /dev/null 2>&1; then echo "a folder that is not ours was replaced" >&2; exit 1; fi
[ -f "$ext/extension.js" ] || { echo "a foreign folder was damaged" >&2; exit 1; }
unset KPT_LOG XDG_DATA_HOME
echo "install: ok"

echo "== the Plasma widget and the GNOME extension: their packages, the shared logic and the commands the Plasma popup sends"
node --disable-warning=ExperimentalWarning --test "$here/tests/widgets.test.mjs"
