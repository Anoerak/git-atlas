#!/bin/bash

# Copies the kit into another repository, or updates the copy there. Project files that exist are never overwritten.
# Usage: kit/install.sh <path to the repository>

set -euo pipefail

SOURCE=$(cd "$(dirname "$0")" && pwd)
[[ $# -eq 1 ]] || { echo "Usage: $0 <path to the repository>" >&2; exit 1; }
TARGET=$(git -C "$1" rev-parse --show-toplevel)
[[ $TARGET/kit != "$SOURCE" ]] || { echo "That is the repository this kit is in." >&2; exit 1; }

mkdir -p "$TARGET/kit"
cp -R "$SOURCE/." "$TARGET/kit/"

name=$(basename "$TARGET")
[[ -e $TARGET/kit.config.sh ]] || sed "s/__PROJECT__/$name/" "$SOURCE/templates/kit.config.sh" > "$TARGET/kit.config.sh"
[[ -e $TARGET/kit.local.sh ]] || cp "$SOURCE/templates/kit.local.sh" "$TARGET/kit.local.sh"
grep -qx 'kit.local.sh' "$TARGET/.gitignore" 2>/dev/null || printf '\nkit.local.sh\n' >> "$TARGET/.gitignore"

if [[ ! -e $TARGET/Makefile ]]; then
    echo 'include kit/make/kit.mk' > "$TARGET/Makefile"
elif ! grep -q 'kit/make/kit.mk' "$TARGET/Makefile"; then
    echo "Add this line at the end of $TARGET/Makefile (check for targets with the same names):"
    echo "  include kit/make/kit.mk"
fi

echo "Kit installed in $TARGET. Edit kit.config.sh and kit.local.sh, then run: make github-setup"
