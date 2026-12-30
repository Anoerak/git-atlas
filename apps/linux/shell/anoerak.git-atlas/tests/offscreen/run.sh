#!/bin/bash
# Offscreen checks of the plugin with the shell's own Quickshell, in a config of its own: nothing on the screen, the running shell and
# the user's plugins untouched. Usage: run.sh look OUT.png | title OUT.png | tips OUT.png | keys | panel | words | feed
#   look   draws the bar widget in four states and the card in six, from a sample feed, into a picture
#   title  draws the header of the card with a long repository and branch name at three widths, and the chip rolling
#   tips   checks the tooltip text of the rows and pills against Model.js, and draws some of them held open into a picture
#   keys   drives the card's keys, menu and commit box and compares the commands it sends with what is expected
#   panel  loads the widget with its panel over a stand-in for KeyboardPanel (the real one needs layer shell), opens it and closes it
#   words  runs the card in French, then changes the language of the shell while it shows and checks that the card follows
#   feed   runs Feed.qml against real files: replaced by rename, written in a row, past the size limit, a pipe, a device, a folder
set -eu

here=$(cd "$(dirname "$0")" && pwd)
plugin=$(cd "$here/../.." && pwd)
mode=${1:?look OUT.png | keys | panel | words}
shot=${2:-}
{ [ "$mode" != look ] && [ "$mode" != title ] && [ "$mode" != tips ]; } || [ -n "$shot" ] || { echo "$mode needs an output file" >&2; exit 2; }
shell_dir=${OMARCHY_PATH:-/usr/share/omarchy}/shell
[ -d "$shell_dir" ] || { echo "no Omarchy shell at $shell_dir" >&2; exit 2; }
command -v quickshell > /dev/null || { echo "quickshell is not installed" >&2; exit 2; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/config/Ui" "$work/state"
for item in "$shell_dir"/*; do
  name=$(basename "$item")
  case $name in shell.qml | Ui) continue ;; esac
  ln -s "$item" "$work/config/$name"
done
for item in "$shell_dir"/Ui/*; do
  name=$(basename "$item")
  if [ "$mode" = panel ] && [ "$name" = KeyboardPanel.qml ]; then
    cp "$here/stub_keyboard_panel.qml" "$work/config/Ui/$name"
  else
    ln -s "$item" "$work/config/Ui/$name"
  fi
done

# ATLAS_FEED names another script that prints a feed (the marketplace screenshots use one).
python3 -I "${ATLAS_FEED:-$here/sample_feed.py}" > "$work/feed.json"
case $mode in look) template=look.qml.tpl ;; title) template=title.qml.tpl ;; tips) template=tips.qml.tpl ;; keys) template=keys.qml.tpl ;; panel) template=panel.qml.tpl ;; words) template=words.qml.tpl ;; feed) template=feed.qml.tpl ;; *) echo "unknown mode $mode" >&2; exit 2 ;; esac
python3 -I - "$here/$template" "$work" "$plugin" "$work/shot.png" << 'PY'
import sys
template, work, plugin, shot = sys.argv[1:]
text = open(template).read()
text = text.replace("__FEED__", open(work + "/feed.json").read()).replace("__PLUGIN__", plugin).replace("__SHOT__", shot)
open(work + "/config/shell.qml", "w").write(text)
PY

# The feed the widget reads by itself is looked for here, so a feed of the user's is never shown or touched. The language is pinned
# the same way: the checks read English, whatever the user's own language is (CARD_LANGUAGE=ru looks at the card in another one), and
# the words check starts in French.
export XDG_STATE_HOME="$work/state"
# The feed check makes every read linger for 0.3 s after its bytes are out, so that a write during a read is certain, not a matter of luck.
if [ "$mode" = feed ]; then
  mkdir "$work/bin"
  printf '#!/bin/sh\n/usr/bin/head "$@"\nsleep 0.3\n' > "$work/bin/head"
  chmod +x "$work/bin/head"
  export PATH="$work/bin:$PATH"
fi
if [ "$mode" = words ]; then printf fr > "$work/language"; else printf '%s' "${CARD_LANGUAGE:-en}" > "$work/language"; fi
export OMARCHY_LANGUAGE_FILE="$work/language"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_QPA_PLATFORMTHEME= QT_STYLE_OVERRIDE= \
  timeout 60 quickshell -p "$work/config" --no-color > "$work/log" 2>&1 < /dev/null &
pid=$!
for _ in $(seq 1 100); do
  grep -qE "PREVIEW_SAVED|PREVIEW_DONE|PREVIEW_ERROR" "$work/log" && break
  sleep 0.5
done
sleep 0.3
kill "$pid" 2> /dev/null || true

# Warnings about the plugin's own files, the checks and the errors; the shell's own notes about the compositor are left out.
grep -E "WARN|ERROR|PREVIEW|CHECK|PANEL|OPENING|AFTER|got  |want " "$work/log" \
  | grep -v "hyprland-toplevel\|window masks\|QT_QPA_PLATFORM\|--- WARNING" | sed -E 's/^ *DEBUG qml: //' | cut -c1-240 || true

bad=0
grep -qE "PREVIEW_ERROR|CHECK FAIL" "$work/log" && bad=1
grep -E "WARN" "$work/log" | grep -q "$plugin" && bad=1
case $mode in
  look | title | tips) [ -s "$work/shot.png" ] && cp "$work/shot.png" "$shot" && echo "saved $shot" || bad=1 ;;
  keys) grep -q "PREVIEW_DONE failed=0" "$work/log" || bad=1 ;;
  panel) grep -q "PANEL_CARD .*live=true.*focusTarget=true" "$work/log" && grep -q "AFTER_DISMISS popupOpen=false" "$work/log" || bad=1 ;;
  words) grep -q "PREVIEW_DONE failed=0" "$work/log" || bad=1 ;;
  feed) grep -q "PREVIEW_DONE failed=0" "$work/log" || bad=1 ;;
esac
[ "$bad" = 0 ] && echo "$mode: ok" || { echo "$mode: FAILED"; exit 1; }
