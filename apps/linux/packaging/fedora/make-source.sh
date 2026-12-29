#!/bin/bash
# Makes the two archives that git-atlas.spec builds from. Usage: make-source.sh source|vendor OUTDIR
#   source  the files of apps/linux and the LICENSE, laid out as in the repository, from the working tree (needs git); files that git
#           ignores, such as target/, are left out
#   vendor  the crates the program uses, written by cargo vendor, from the folder that the source archive unpacks to; run it in that
#           folder's apps/linux (needs cargo, and the network unless the crates are cached)
set -euo pipefail

mode=${1:?usage: make-source.sh source|vendor OUTDIR}
out=$(mkdir -p "${2:?usage: make-source.sh source|vendor OUTDIR}" && cd "$2" && pwd)
here="$(cd "$(dirname "$0")/../.." && pwd)"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
name=git-atlas-$version

# The same bytes for the same files: sorted, no owners, no clock, and gzip without a name or a date.
pack() { tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-01-01 00:00:00' "$@" | gzip -n -9; }

case $mode in
  source)
    root=$(git -C "$here" rev-parse --show-toplevel)
    cd "$root"
    list=$(mktemp)
    trap 'rm -f "$list"' EXIT
    # What git knows or would add, minus what was deleted in the working tree.
    git ls-files -z --cached --others --exclude-standard -- apps/linux LICENSE |
      while IFS= read -r -d '' file; do [ -e "$file" ] && printf '%s\0' "$file"; done > "$list"
    pack --null -T "$list" --transform "s,^,$name/," -cf - > "$out/$name.tar.gz"
    echo "$out/$name.tar.gz"
    ;;
  vendor)
    cd "$here"
    cargo vendor --locked vendor > /dev/null
    pack -cf - vendor > "$out/$name-vendor.tar.gz"
    rm -r vendor
    echo "$out/$name-vendor.tar.gz"
    ;;
  *) echo "usage: make-source.sh source|vendor OUTDIR" >&2; exit 2 ;;
esac
