#!/usr/bin/env bash
# Creates or updates every label of .github/labels.tsv on the repository gh points at (GH_REPO, or the current one).
# A label the file does not declare is listed and left alone.
set -eu
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
command -v gh >/dev/null || { echo "sync-labels: gh is not installed" >&2; exit 1; }

while IFS=$'\t' read -r name color description; do
  [ -z "$name" ] && continue
  gh label create "$name" --color "$color" --description "$description" --force >/dev/null
  echo "ok  $name"
done < .github/labels.tsv

declared=$(cut -f1 .github/labels.tsv)
gh label list --limit 200 --json name --jq '.[].name' | while IFS= read -r name; do
  grep -Fxq -- "$name" <<< "$declared" || echo "not declared: $name"
done
