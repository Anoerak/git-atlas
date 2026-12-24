#!/bin/bash
# Everything that can be checked about the Omarchy shell plugin without a screen: the logic under node, the kit's own validation, and the
# offscreen runs of the card and the panel. What it cannot check is the real KeyboardPanel: that needs the user's bar (see README.md).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
plugin=$here/anoerak.git-atlas

echo "== logic under node"
node --disable-warning=ExperimentalWarning --test "$plugin/tests"

echo "== the kit's validation"
omarchy plugin validate "$plugin"

echo "== the card's keys and commit box, offscreen"
"$plugin/tests/offscreen/run.sh" keys

echo "== the widget and its panel, offscreen"
"$plugin/tests/offscreen/run.sh" panel
