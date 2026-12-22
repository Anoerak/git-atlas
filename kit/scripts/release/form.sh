#!/bin/bash

# Interactive release: picks the version, runs the checks and turns a release-drafter draft into a release.
# Usage: scripts/release/form.sh [--dry-run]
# --dry-run asks the same questions but prints the GitHub changes instead of making them.

DIR="$(cd "$(dirname "$0")" && pwd)"
source "$DIR/../lib/config.sh"
source "$DIR/../lib/ui.sh"
source "$DIR/version.sh"
source "$DIR/github.sh"

DRY_RUN=false
if [[ ${1:-} == "--dry-run" ]]; then
    DRY_RUN=true
fi

preflight() {
    local upstream
    cd "$(git rev-parse --show-toplevel)" || fail "Not a git repository"
    # A dry run reads GitHub too, so these two stop it as well.
    command -v gh >/dev/null || fail "gh is not installed, see https://cli.github.com"
    gh auth status >/dev/null 2>&1 || fail "gh is not signed in, run: gh auth login"
    use_repo_host

    BRANCH=$(git branch --show-current)
    [[ -n $BRANCH ]] || problem "Check out a branch first. The release is made from the checked out commit."
    git diff --quiet && git diff --cached --quiet || problem "Tracked files have uncommitted changes. Commit or stash them first."

    REMOTE=$(git config "branch.$BRANCH.remote" 2>/dev/null)
    if [[ -z $REMOTE ]]; then
        problem "${BRANCH:-HEAD} is not on GitHub yet. Run: git push -u origin HEAD"
        REMOTE=origin
    fi
    git fetch --tags --quiet "$REMOTE" || fail "Could not fetch from $REMOTE"
    SHA=$(git rev-parse HEAD)
    upstream=$(git rev-parse '@{u}' 2>/dev/null)
    if [[ -n $upstream && $SHA != "$upstream" ]]; then
        problem "$BRANCH and its GitHub branch differ. Push or pull first, so the checks cover what gets tagged."
    fi
    BRANCH=${BRANCH:-detached HEAD}

    echo -e "${DIM}Branch:${RESET} ${BOLD}${MAGENTA}$BRANCH${RESET} ${DIM}at${RESET} ${BOLD}$(git rev-parse --short HEAD)${RESET}"
}

# Several products can share a repository, each with its own tag prefix and changelog.
choose_product() {
    local prefixes=() entry
    for entry in "${KIT_RELEASES[@]}"; do prefixes+=("${entry%%|*}"); done
    if [[ ${#prefixes[@]} -gt 1 ]]; then
        menu "Which tag prefix?" "${prefixes[@]}"
        PREFIX=$MENU_ANSWER
    else
        PREFIX=${prefixes[0]}
    fi
    CHANGELOG=""
    for entry in "${KIT_RELEASES[@]}"; do
        [[ ${entry%%|*} == "$PREFIX" && $entry == *"|"* ]] && CHANGELOG=${entry#*|}
    done
}

# The tags of this product, renamed to v<version> for the version rules.
product_tags() {
    git tag --list "$PREFIX*" | sed "s|^$PREFIX|v|"
}

choose_version() {
    local milestones suggestions custom y m p
    menu "What kind of release?" alpha beta rc stable
    TYPE=$MENU_ANSWER

    LATEST=$(product_tags | release_latest)
    echo -e "${DIM}Latest release tag:${RESET} ${BOLD}${LATEST:+$PREFIX${LATEST#v}}${RESET}"

    milestones=$(gh api 'repos/{owner}/{repo}/milestones' --jq '.[].title' 2>/dev/null | grep -E '^[0-9]+\.[0-9]+\.[0-9]+$')
    IFS=. read -r y m p <<< "$(sed -E 's/^v//; s/-.*//' <<< "${LATEST:-v0.0.0}")"
    milestones="$milestones $y.$((10#$m + 1)).0 $((10#$y + 1)).0.0"
    # shellcheck disable=SC2086
    suggestions=$(release_suggest "${LATEST:-v0.0.0}" "$TYPE" $milestones)
    # shellcheck disable=SC2086
    menu "Which version?" $suggestions "Other version"
    TAG=$MENU_ANSWER

    while [[ $TAG == "Other version" ]]; do
        echo -ne "${YELLOW}Version${RESET} ${DIM}(e.g. 1.2.0 or 1.2.0-rc.1)${RESET}: "
        read -r custom || exit 1
        custom=v${custom#v}
        if ! release_valid_tag "$custom"; then
            echo -e "${RED}Not a release version${RESET}"
        elif [[ $(release_kind "$custom") != "$TYPE" ]]; then
            echo -e "${RED}$custom is not a $TYPE version${RESET}"
        elif [[ -n $LATEST && $(release_key "$custom") < $(release_key "$LATEST") ]] && ! confirm "$custom is lower than $LATEST. Use it anyway?" n; then
            continue
        else
            TAG=$custom
        fi
    done

    VERSION=${TAG#v}
    TAG=$PREFIX$VERSION
    git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && fail "$TAG already exists"
    echo -e "${GREEN}✓${RESET} Version: ${BOLD}$TAG${RESET}"
}

check_changelog() {
    local heading="## [$VERSION]"
    [[ $TYPE == stable && -n $CHANGELOG && -f $CHANGELOG ]] || return 0
    if ! grep -qF -e "$heading" -e "## $VERSION" "$CHANGELOG"; then
        echo -e "${YELLOW}ℹ${RESET} $CHANGELOG has no '$heading' section."
        confirm "Continue anyway?" n || exit 1
    fi
}

run_checks() {
    local default=y note=
    if [[ $DRY_RUN == true ]]; then
        default=n
        note=" (a dry run skips it unless you answer y)"
    fi
    echo ""
    if confirm "Run make precommit on this commit?$note" "$default"; then
        make precommit ALL=1 || fail "make precommit failed. Nothing was released."
        echo -e "${GREEN}✓${RESET} Checks passed"
    else
        echo -e "${YELLOW}ℹ${RESET} Checks skipped"
    fi
}

echo ""
echo -e "${BLUE}${BOLD}╔════════════════════════════════════════════╗${RESET}"
echo -e "${BLUE}${BOLD}║            Release Helper                  ║${RESET}"
echo -e "${BLUE}${BOLD}╚════════════════════════════════════════════╝${RESET}"
[[ $DRY_RUN == true ]] && echo -e "${YELLOW}Dry run: nothing will be changed on GitHub.${RESET}"

preflight
choose_product
choose_version
check_changelog
run_checks
choose_options
summary
release
