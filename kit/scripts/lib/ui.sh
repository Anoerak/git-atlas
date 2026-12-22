#!/bin/bash

# Colours and prompts shared by the interactive commands (release, pr). Sourced, so it only defines things.
# problem and gh_write follow DRY_RUN, which the command sets.


RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
MAGENTA='\033[0;35m'
BOLD='\033[1m'
DIM='\033[2m'
RESET='\033[0m'

fail() {
    echo -e "${RED}✗ $1${RESET}"
    exit 1
}

# Something a real run cannot go on with. A dry run only warns, so the whole flow can be tried from any state.
problem() {
    if [[ $DRY_RUN == true ]]; then
        echo -e "${YELLOW}⚠ $1 A real run would stop here.${RESET}"
    else
        fail "$1"
    fi
}

# gh api asks the default host (github.com for this user) unless told otherwise, while gh repo and gh pr follow
# the git remote. A repository on GitHub Enterprise then answers 404 to every gh api call. Pins the host once.
use_repo_host() {
    local url
    url=$(gh repo view --json url --jq .url 2>/dev/null) || fail "gh cannot find the GitHub repository of this checkout, check the remote."
    url=${url#*://}
    export GH_HOST=${url%%/*}
}

# Asks a yes/no question. $2 is the answer taken on Enter.
confirm() {
    local answer
    echo -ne "${YELLOW}$1${RESET} ${DIM}(y/n, Enter = $2)${RESET}: "
    read -r answer || return 1
    answer=${answer:-$2}
    [[ $answer =~ ^[Yy] ]]
}

# Shows numbered options and puts the chosen one in MENU_ANSWER. MENU_DEFAULT=<n> makes Enter pick option n.
menu() {
    local title=$1 i=1 option reply hint=
    shift
    echo ""
    echo -e "${CYAN}${BOLD}${title}${RESET}"
    for option in "$@"; do
        echo -e "${GREEN}${i})${RESET} ${option}"
        i=$((i + 1))
    done
    [[ -n ${MENU_DEFAULT:-} ]] && hint=" ${DIM}(Enter = $MENU_DEFAULT)${RESET}"
    while true; do
        echo -ne "${YELLOW}Select${RESET}${hint}: "
        read -r reply || exit 1
        reply=${reply:-${MENU_DEFAULT:-}}
        if [[ $reply =~ ^[0-9]+$ ]] && ((reply >= 1 && reply <= $#)); then
            MENU_ANSWER=${!reply}
            return
        fi
        echo -e "${RED}Invalid choice${RESET}"
    done
}

# Runs a command that changes git or GitHub, or only prints it in a dry run. Arguments with spaces are quoted.
write_cmd() {
    local arg shown=
    if [[ $DRY_RUN != true ]]; then
        "$@"
        return
    fi
    for arg in "$@"; do
        if [[ $arg == *[[:space:]]* ]]; then shown+=" \"$arg\""; else shown+=" $arg"; fi
    done
    echo -e "${MAGENTA}[dry run]${RESET}${shown}"
}

gh_write() { write_cmd gh "$@"; }
git_write() { write_cmd git "$@"; }
