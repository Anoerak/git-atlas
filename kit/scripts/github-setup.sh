#!/bin/bash

# Writes the GitHub files of the kit into .github. The PR Title workflow is rewritten from KIT_MODULES;
# every other file is copied only when it does not exist yet. Nothing is sent to GitHub.

DIR=$(cd "$(dirname "$0")" && pwd)
source "$DIR/lib/config.sh"
source "$DIR/lib/ui.sh"
templates="$KIT_DIR/templates/github"

modules=$(printf "'%s', " "${KIT_MODULES[@]}")
mkdir -p .github/workflows .github/hooks
sed "s/__MODULES__/${modules%, }/" "$templates/workflows/pr-title.yml" > .github/workflows/pr-title.yml
echo -e "${GREEN}✓${RESET} .github/workflows/pr-title.yml"

files=(PULL_REQUEST_TEMPLATE.md copilot-instructions.md hooks/git-guard.json)
[[ $KIT_MILESTONE == required ]] && files+=(workflows/milestone.yml)
for file in "${files[@]}"; do
    if [[ -e .github/$file ]]; then
        echo -e "${DIM}kept .github/$file${RESET}"
        continue
    fi
    sed "s/__PROJECT__/$KIT_PROJECT/g" "$templates/$file" > ".github/$file"
    echo -e "${GREEN}✓${RESET} .github/$file"
done
