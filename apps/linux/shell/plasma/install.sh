#!/bin/bash
# Installs the Plasma widget for the user with kpackagetool6. It cannot put the widget on a panel: that is Add Widgets in Plasma.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
command -v kpackagetool6 > /dev/null || { echo "kpackagetool6 is not installed (Plasma 6 is needed)" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
bash "$here/../build.sh" plasma "$work/dev.gitatlas.widget"
if kpackagetool6 --type Plasma/Applet --show dev.gitatlas.widget > /dev/null 2>&1; then
  kpackagetool6 --type Plasma/Applet --upgrade "$work/dev.gitatlas.widget"
  # Plasma keeps the code of a widget it has loaded; restarting its shell redraws the panels, so that is left to the user.
  echo "Updated the Git Atlas widget. Plasma loads the new version when its shell restarts: systemctl --user restart plasma-plasmashell"
else
  kpackagetool6 --type Plasma/Applet --install "$work/dev.gitatlas.widget"
  echo "Installed the Git Atlas widget. To put it on a panel: right click the panel, Add Widgets, Git Atlas."
fi
