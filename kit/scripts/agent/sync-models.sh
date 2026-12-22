#!/usr/bin/env bash
#
# Writes model, model-policy and reasoning-effort into every agent's frontmatter from the table in
# .github/agent-context/model-policy.md, the single source. check.sh fails on any drift.

set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/../lib/config.sh"

POLICY=".github/agent-context/model-policy.md"
failed=0
written=0

if [ ! -f "$POLICY" ]; then
    echo "No $POLICY in this repository, nothing to write."
    exit 0
fi

for file in .github/agents/*.agent.md; do
    [ -e "$file" ] || continue
    slug=$(basename "$file" .agent.md)

    row=$(awk -F'|' -v slug="$slug" '
        function trim(v) { gsub(/^[ \t]+|[ \t]+$/, "", v); gsub(/`/, "", v); return v }
        NF >= 7 && trim($2) == slug { print trim($5) "\t" trim($6) "\t" trim($7); exit }
    ' "$POLICY")

    if [ -z "$row" ]; then
        printf '  %s is not in the model policy table\n' "$slug"
        failed=$((failed + 1))
        continue
    fi

    IFS=$'\t' read -r model binding effort <<<"$row"

    if ! grep -q '^user-invocable:' "$file"; then
        printf '  %s has no user-invocable line to anchor the model lines\n' "$slug"
        failed=$((failed + 1))
        continue
    fi

    tmp=$(mktemp)
    awk -v model="$model" -v binding="$binding" -v effort="$effort" '
        /^---$/ { fence++ }
        fence == 1 && /^(model|model-policy|reasoning-effort):/ { next }
        { print }
        fence == 1 && /^user-invocable:/ {
            printf "model: \x27%s\x27\n", model
            if (binding == "required") { print "model-policy: required" }
            if (effort != "default")   { printf "reasoning-effort: %s\n", effort }
        }
    ' "$file" > "$tmp"
    cat "$tmp" > "$file"
    rm -f "$tmp"
    written=$((written + 1))
done

[ "$failed" -eq 0 ] || exit 1

printf 'Model lines written for %d agent(s). Run make agent-context to confirm.\n' "$written"
