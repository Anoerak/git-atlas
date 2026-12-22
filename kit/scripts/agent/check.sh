#!/usr/bin/env bash
#
# Recognized backticked repo paths in the agent context must still exist.
#
# Agents act on these files, so a stale fact is worse than a missing one: the
# architecture notes claimed an `intranet` module owned login long after the
# module was deleted. This turns that class of rot into a failing check.
#
# Placeholders are skipped: anything containing < > * or a trailing ellipsis.

set -uo pipefail

source "$(cd "$(dirname "$0")" && pwd)/../lib/config.sh"

CONTEXT_DIR=".github/agent-context"
missing=0
checked=0

if [ ! -d "$CONTEXT_DIR" ] && [ ! -d .github/agents ]; then
    echo "No agent context or agents in this repository, nothing to check."
    exit 0
fi

while IFS= read -r file; do
    while IFS= read -r path; do
        case "$path" in
            *'<'*|*'>'*|*'*'*|*'…'*) continue ;;
        esac

        # A citation can include a line number, which is not part of the path.
        if [[ "$path" =~ ^(.*):[0-9]+$ ]]; then
            path="${BASH_REMATCH[1]}"
        fi

        # Only things that look like repo paths: a slash plus a known root or extension.
        [[ $path =~ ^($KIT_CONTEXT_ROOTS)/ ]] || continue

        checked=$((checked + 1))
        [ -e "$path" ] && continue

        printf '  %s\n    cited in %s\n' "$path" "$file"
        missing=$((missing + 1))
    done < <(grep -oE '`[@A-Za-z0-9_./-]+(:[0-9]+)?`' "$file" | tr -d '`' | grep '/' | sort -u)
done < <(find "$CONTEXT_DIR" -name '*.md' -type f | sort)

if [ "$missing" -gt 0 ]; then
    printf '\n%d stale path(s) in %s, %d checked.\n' "$missing" "$CONTEXT_DIR" "$checked"
    printf 'Fix or delete the bullet. Run the yoda agent to consolidate.\n'
    exit 1
fi

# Model assignments drift silently: a wrong string falls back to the default rather
# than erroring, so the policy table and the frontmatter must be compared directly.
POLICY="$CONTEXT_DIR/model-policy.md"
drift=0
agents=0
slug_list=""

if ! ls .github/agents/*.agent.md >/dev/null 2>&1; then
    printf 'Agent context clean: %d cited path(s) exist.\n' "$checked"
    exit 0
fi

field() { sed -n "s/^$2: *//p" "$1" | head -1; }

for file in .github/agents/*.agent.md; do
    [ -e "$file" ] || continue
    slug=$(basename "$file" .agent.md)   # filename == name: == roster entry
    agents=$((agents + 1))
    slug_list="$slug_list$slug"$'\n'

    if [ "$(field "$file" name)" != "$slug" ]; then
        printf '  %s: name is %s, the filename says %s\n' "$slug" "$(field "$file" name)" "$slug"
        drift=$((drift + 1))
    fi

    actual=$(sed -n "s/^model: *'\(.*\)'\$/\1/p" "$file" | head -1)
    actual_binding=$(field "$file" model-policy)
    actual_effort=$(field "$file" reasoning-effort)

    # Column padding in the policy table is cosmetic and gets reflowed by editors,
    # so match on trimmed cells rather than on exact spacing.
    row=$(awk -F'|' -v slug="$slug" '
        function trim(v) { gsub(/^[ \t]+|[ \t]+$/, "", v); gsub(/`/, "", v); return v }
        NF >= 7 && trim($2) == slug { print trim($5) "\t" trim($6) "\t" trim($7); exit }
    ' "$POLICY")

    if [ -z "$row" ]; then
        printf '  %s is not in the model policy table\n' "$slug"
        drift=$((drift + 1))
        continue
    fi

    IFS=$'\t' read -r wanted binding effort <<<"$row"
    wanted_binding=""
    [ "$binding" = "required" ] && wanted_binding="required"
    wanted_effort=""
    [ "$effort" != "default" ] && wanted_effort="$effort"

    if [ "$actual" != "$wanted" ]; then
        printf '  %s: model %s, policy %s\n' "$slug" "$actual" "$wanted"
        drift=$((drift + 1))
    fi
    if [ "$actual_binding" != "$wanted_binding" ]; then
        printf '  %s: model-policy "%s", policy "%s"\n' "$slug" "$actual_binding" "$wanted_binding"
        drift=$((drift + 1))
    fi
    if [ "$actual_effort" != "$wanted_effort" ]; then
        printf '  %s: reasoning-effort "%s", policy "%s"\n' "$slug" "$actual_effort" "$wanted_effort"
        drift=$((drift + 1))
    fi
done

if [ "$drift" -gt 0 ]; then
    printf '\n%d mismatch(es) between the agents and %s.\n' "$drift" "$POLICY"
    printf 'Run make agent-models to rewrite the model lines from the table.\n'
    exit 1
fi

# Local delegation resolves names exactly and case sensitively, and a miss fails without a message.
# REDLEADER dispatches to everyone else; every other agent may only name agents that exist.
roster=0
if [ -e .github/agents/REDLEADER.agent.md ]; then
    listed=$(sed -n 's/^agents: *\[\(.*\)\]$/\1/p' .github/agents/REDLEADER.agent.md | tr ',' '\n' | tr -d ' ' | sort)
    expected=$(printf '%s' "$slug_list" | grep -vx REDLEADER | sort)
    if [ "$listed" != "$expected" ]; then
        printf '  REDLEADER agents: lists\n%s\n  but the agent files are\n%s\n' "$listed" "$expected"
        roster=$((roster + 1))
    fi
fi

for file in .github/agents/*.agent.md; do
    [ -e "$file" ] || continue
    for named in $(sed -n 's/^agents: *\[\(.*\)\]$/\1/p' "$file" | tr ',' ' '); do
        if ! printf '%s' "$slug_list" | grep -qx "$named"; then
            printf '  %s names %s, which is not an agent file\n' "$(basename "$file" .agent.md)" "$named"
            roster=$((roster + 1))
        fi
    done
done

if [ "$roster" -gt 0 ]; then
    printf '\n%d roster mismatch(es) in .github/agents.\n' "$roster"
    exit 1
fi

printf 'Agent context clean: %d cited path(s) exist, %d agent model(s) match policy.\n' \
    "$checked" "$agents"
