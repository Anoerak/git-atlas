#!/bin/bash
#
# Git pre-commit hook
# Runs pre-commit checks before allowing a commit
#
# Install with: make install-hooks
# Bypass with:  git commit --no-verify
#

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
RESET='\033[0m'

# Run the precommit checks; the runner prints its own header and verdict
make precommit
RESULT=$?

if [ $RESULT -ne 0 ]; then
    echo -e "  ${YELLOW}Fix the issues above, or ${CYAN}git commit --no-verify${YELLOW} to bypass.${RESET}"
    echo ""

    # Check if running in interactive terminal
    if [ -t 0 ]; then
        echo -ne "  ${YELLOW}Force commit anyway? [y/N]:${RESET} "
        read -r response
        if [[ "$response" =~ ^[Yy]$ ]]; then
            echo -e "  ${YELLOW}⚠${RESET} Forcing commit despite failed checks..."
            exit 0
        fi
    fi

    echo -e "  ${RED}✘${RESET} Commit aborted."
    echo ""
    exit 1
fi

exit 0
