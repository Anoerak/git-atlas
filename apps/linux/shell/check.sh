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

echo "== the catalogs of the widgets: current, complete, same places as the English, in every language"
python3 -I "$here/../tools/shell_i18n.py" check

echo "== the install script, in a folder of its own, with stand-ins for the omarchy, omarchy-shell and omarchy-restart-shell commands"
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
# "shell ping" answers unless the shell is said to be down.
[ "$*" != "shell ping" ] || [ "${SHELL_DOWN:-}" != yes ]
STUB
cat > "$work/bin/omarchy-restart-shell" << 'STUB'
#!/bin/sh
echo "omarchy-restart-shell" >> "$OMARCHY_LOG"
[ "${RESTART_FAILS:-}" != yes ]
STUB
chmod +x "$work/bin/omarchy" "$work/bin/omarchy-shell" "$work/bin/omarchy-restart-shell"
export OMARCHY_LOG="$work/log" XDG_CONFIG_HOME="$work/home"
target=$work/home/omarchy/plugins/anoerak.git-atlas
install() { PATH="$work/bin:$PATH" bash "$here/install.sh" "$@"; }
times() { grep -c "^$1" "$work/log" || true; }
fail() { echo "$1" >&2; exit 1; }
# What an older install would have left: a changed file, one that is gone from the plugin, one in a folder that is gone, one missing.
age() {
  echo "// old" >> "$target/Card.qml"
  echo x > "$target/Gone.qml"
  mkdir -p "$target/sub" && echo y > "$target/sub/Gone.qml"
  rm -f "$target/Hints.qml"
}

install > /dev/null
[ -f "$target/manifest.json" ] && [ -f "$target/Card.qml" ] && [ -f "$target/.installed-by-git-atlas" ] || fail "the copy is missing files"
[ -f "$target/i18n/en.json" ] && [ -f "$target/i18n/fr.json" ] && [ -f "$target/Words.qml" ] || fail "the copy is missing the catalogs"
[ ! -e "$target/tests" ] || fail "the copy has the tests"
grep -q "^bar put anoerak.git-atlas --section centerEnd" "$work/log" || fail "the first install did not put the widget on the bar"
[ "$(times omarchy-restart-shell)" = 0 ] || fail "a first install restarted the shell: it finds a new plugin by itself"

: > "$work/log"
install > "$work/out"
grep -q "up to date" "$work/out" || fail "an update of nothing did not say so"
! grep -q "bar put" "$work/log" || fail "an update touched the bar"
[ "$(times omarchy-restart-shell)" = 0 ] || fail "an update that changed nothing restarted the shell"

age
: > "$work/log"
install > "$work/out"
cmp -s "$here/anoerak.git-atlas/Card.qml" "$target/Card.qml" || fail "a changed file was not put back"
[ -f "$target/Hints.qml" ] || fail "a missing file was not put back"
[ ! -e "$target/Gone.qml" ] && [ ! -e "$target/sub" ] || fail "files that the plugin no longer has were left"
[ -f "$target/.installed-by-git-atlas" ] || fail "the marker went"
ls "$target" | grep -q "\.part$" && fail "a half-copied file was left"
! grep -q "bar put" "$work/log" || fail "an update touched the bar"
[ "$(times omarchy-restart-shell)" = 1 ] || fail "an update that changed the plugin did not restart the shell exactly once"
! grep -q "reloadPlugins" "$work/log" || fail "it asked for a reload, which does not refresh a file another one imports"
grep -q "up to date" "$work/out" && fail "a changed plugin was reported as up to date"

age; : > "$work/log"
install --no-restart > "$work/out"
[ "$(times omarchy-restart-shell)" = 0 ] || fail "--no-restart restarted the shell"
grep -q "omarchy-restart-shell" "$work/out" || fail "--no-restart did not say how to restart"

age; : > "$work/log"
SHELL_DOWN=yes install > "$work/out" || fail "an update failed while the shell was down"
[ "$(times omarchy-restart-shell)" = 0 ] || fail "it restarted a shell that is not running"
grep -q "not running" "$work/out" || fail "a shell that is not running was not said"

age; : > "$work/log"
RESTART_FAILS=yes install > "$work/out" || fail "an update failed because the restart did"
grep -q "did not restart" "$work/out" || fail "a restart that failed was not reported"

rm -r "$target"; mkdir "$target"
if install > /dev/null 2>&1; then fail "it replaced a folder that is not its own"; fi
rm -r "$target"
: > "$work/log"
install --link --no-bar > /dev/null
[ -L "$target" ] || fail "--link did not link"
! grep -q "bar put" "$work/log" || fail "--no-bar touched the bar"
[ "$(times omarchy-restart-shell)" = 0 ] || fail "--link restarted the shell"
install > /dev/null
[ -d "$target" ] && [ ! -L "$target" ] || fail "a link was not replaced by a copy"
[ "$(times omarchy-restart-shell)" = 1 ] || fail "replacing a link by a copy did not restart the shell"

# No omarchy-shell command must not fail the install. A stand-in that is "not found" stands for it: deleting the stub would let the real
# command, which is on the PATH of an Omarchy machine, reach the shell of whoever runs this.
age; printf '#!/bin/sh\nexit 127\n' > "$work/bin/omarchy-shell"; : > "$work/log"
install > /dev/null || fail "an update failed without omarchy-shell"
[ "$(times omarchy-restart-shell)" = 0 ] || fail "it restarted a shell it could not reach"
unset OMARCHY_LOG XDG_CONFIG_HOME
echo "install: ok"

echo "== the card's keys and commit box, offscreen"
"$plugin/tests/offscreen/run.sh" keys

echo "== the widget and its panel, offscreen"
"$plugin/tests/offscreen/run.sh" panel

echo "== the card in French, then in Japanese while it shows, offscreen"
"$plugin/tests/offscreen/run.sh" words

echo "== the feed read against real files: rename, writes in a row, past the limit, a pipe, a device, a folder, offscreen"
"$plugin/tests/offscreen/run.sh" feed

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
