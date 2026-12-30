#!/usr/bin/env bash
# Every label that a config, workflow or template applies has to be declared in .github/labels.tsv:
# applying a label the repository lacks fails without a word. Run by CI and by make precommit.
set -u
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

file=.github/labels.tsv
fail=0
bad() { echo "check-labels: $*" >&2; fail=1; }

# The file itself: name, six digit colour and description, separated by tabs, each name once.
while IFS=$'\t' read -r name color description extra; do
  [ -z "$name" ] && continue
  { [ -n "${extra:-}" ] || [ -z "${description:-}" ]; } && bad "$name: want a name, a colour and a description separated by tabs"
  [[ $color =~ ^[0-9a-f]{6}$ ]] || bad "$name: the colour '$color' is not six lowercase hex digits"
  [ "${#description}" -le 100 ] || bad "$name: the description is over 100 characters"
done < "$file"
declared=$(cut -f1 "$file")
dups=$(sort <<< "$declared" | uniq -d)
[ -z "$dups" ] || bad "declared twice: $dups"

# The labels arrive on stdin, one per line; $1 says where they come from.
check() {
  local label
  while IFS= read -r label; do
    [ -z "$label" ] && continue
    grep -Fxq -- "$label" <<< "$declared" || bad "$1 applies '$label', which $file does not declare"
  done
}
inline() { sed -E 's/.*\[(.*)\].*/\1/' | tr ',' '\n' | sed -E 's/^ +| +$//g'; }

check labeler.yml < <(grep -oE '^[A-Za-z][A-Za-z0-9 -]*:' .github/labeler.yml | tr -d ':')
check dependabot.yml < <(grep -hE '^ *labels: *\[' .github/dependabot.yml | inline)
for f in .github/release-drafter-*.yml; do
  check "$f" < <(grep -hE '^ +label: ' "$f" | sed -E 's/^ +label: *//; s/["'\'']//g')
done
for f in .github/ISSUE_TEMPLATE/*.yml; do
  check "$f" < <(grep -hE '^labels: *\[' "$f" | inline)
done
for f in .github/workflows/*.yml; do
  check "$f" < <(grep -hE -- '--add-label +[A-Za-z]' "$f" | sed -E 's/.*--add-label +"?([A-Za-z -]+)"?.*/\1/')
done

[ "$fail" -eq 0 ] && echo "check-labels: ok ($(wc -l < "$file" | tr -d ' ') labels declared)"
exit "$fail"
