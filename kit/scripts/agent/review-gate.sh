#!/usr/bin/env bash
#
# Which changed files need an independent review before work is reported done?
#
# The one definition of "high risk" for the agents. REDLEADER and MAVERICK run it on the finished work:
# any output means someone else reviews the diff, no output means a direct review is enough.
# Compares the working tree with the merge base of <base>, which defaults to the remote's default branch.
#
#   review-gate.sh [base]     the report; empty when no independent review is required
#   review-gate.sh --stdin    classify the paths read from stdin instead of asking git

set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/../lib/config.sh"

LIMIT=$KIT_REVIEW_LIMIT

# reason::pattern. KIT_REVIEW_RULES adds the project's own.
RULES=(
    'pipeline and tooling::^\.github/(workflows|hooks|agents)/|^\.github/copilot-instructions\.md$|^kit/|^kit\.config\.sh$|^(Makefile|Dockerfile)$'
    'dependencies::(^|/)(composer\.json|package\.json|Cargo\.toml|Package\.swift)$'
    ${KIT_REVIEW_RULES[@]+"${KIT_REVIEW_RULES[@]}"}
)

if [ "${1:-}" = "--stdin" ]; then
    paths=$(cat)
else
    base=${1:-$(git symbolic-ref --short refs/remotes/origin/HEAD 2>/dev/null || echo origin/main)}
    merge_base=$(git merge-base "$base" HEAD)
    paths=$({ git diff --no-renames --name-only "$merge_base"; git ls-files --others --exclude-standard; } | sort -u)
fi

count=$(printf '%s\n' "$paths" | grep -c . || true)
report=""

for rule in "${RULES[@]}"; do
    [ -n "$rule" ] || continue
    reason=${rule%%::*}
    pattern=${rule#*::}
    while IFS= read -r path; do
        [ -n "$path" ] && report+="  $path ($reason)"$'\n'
    done < <(printf '%s\n' "$paths" | grep -E "$pattern" || true)
done

[ "$count" -gt "$LIMIT" ] && report+="  $count files changed, more than $LIMIT"$'\n'

[ -z "$report" ] && exit 0

printf 'Independent review required for this diff:\n%s' "$report"
