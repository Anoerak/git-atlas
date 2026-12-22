#!/bin/bash

# The rules for a pull request title, in bash. Sourced after lib/config.sh, so it only defines things.
# A title starts with a module tag, then optional tags, then a sentence: "[Core][Internal] Fix the timeout. Ref #12".
# The modules are KIT_MODULES. `make github-setup` writes the same list into the PR Title workflow.

title_valid() {
    local pattern='^\[('"$(IFS='|'; echo "${KIT_MODULES[*]}")"')\](\[[^][]+\])*:? [^[:space:]]'
    [[ $1 =~ $pattern ]]
}

# The module's name for its branch slug (core gives Core). Fails for anything else.
module_name() {
    local module slug
    slug=$(echo "$1" | tr '[:upper:]' '[:lower:]')
    for module in "${KIT_MODULES[@]}"; do
        if [[ $(echo "$module" | tr '[:upper:]' '[:lower:]') == "$slug" ]]; then
            echo "$module"
            return 0
        fi
    done
    return 1
}

trim() {
    local text=$1
    text=${text#"${text%%[![:space:]]*}"}
    printf '%s' "${text%"${text##*[![:space:]]}"}"
}

end_with_period() {
    if [[ $1 == *. ]]; then printf '%s' "$1"; else printf '%s.' "$1"; fi
}

# "add the map" gives "Add the map."
finish_sentence() {
    local text
    text=$(trim "$1")
    end_with_period "$(printf '%s' "${text:0:1}" | tr '[:lower:]' '[:upper:]')${text:1}"
}

# A sentence from a branch description: add-compass-component gives "Add compass component."
branch_sentence() {
    local text=${1//[-_]/ }
    echo "$(echo "${text:0:1}" | tr '[:lower:]' '[:upper:]')${text:1}."
}

# Splits a branch made by make branch, <user>/<type>/<module>/[#<issue>_]<description>, into
# BRANCH_PART_MODULE (a name from KIT_MODULES), BRANCH_PART_ISSUE (a number, or empty) and BRANCH_PART_DESC.
# Fails, with all three empty, for any other branch.
branch_parse() {
    local rest
    BRANCH_PART_MODULE="" BRANCH_PART_ISSUE="" BRANCH_PART_DESC=""
    [[ $1 =~ ^[^/]+/[^/]+/([^/]+)/(.+)$ ]] || return 1
    BRANCH_PART_MODULE=$(module_name "${BASH_REMATCH[1]}") || return 1
    rest=${BASH_REMATCH[2]}
    BRANCH_PART_DESC=$rest
    if [[ $rest =~ ^#([0-9]+)_(.+)$ ]]; then
        BRANCH_PART_ISSUE=${BASH_REMATCH[1]}
        BRANCH_PART_DESC=${BASH_REMATCH[2]}
    fi
}

# The title for a branch made by make branch. Prints nothing and fails for any other branch.
title_from_branch() {
    branch_parse "$1" || return 1
    echo "[$BRANCH_PART_MODULE] $(branch_sentence "$BRANCH_PART_DESC")${BRANCH_PART_ISSUE:+ Ref #$BRANCH_PART_ISSUE}"
}
