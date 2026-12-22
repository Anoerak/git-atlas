#!/bin/bash

# Installs a writer (GitHub Copilot CLI or Claude Code), signs in and checks that it answers.
# Usage: setup.sh [copilot|claude]

DIR=$(cd "$(dirname "$0")" && pwd)
source "$DIR/../lib/config.sh"
source "$DIR/../lib/ui.sh"
source "$DIR/../lib/writer.sh"

WRITER=${1:-}
if [[ -z $WRITER ]]; then
    menu "Which one?" Copilot Claude
    WRITER=$(echo "$MENU_ANSWER" | tr '[:upper:]' '[:lower:]')
fi
[[ $WRITER == copilot || $WRITER == claude ]] || fail "Use copilot or claude."

writer_ask "Reply with the single word OK." || fail "$(writer_title "$WRITER") is not ready yet. Run make writer-setup again."
echo -e "${GREEN}${BOLD}✓ $(writer_title "$WRITER") is ready.${RESET}"
