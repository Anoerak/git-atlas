#!/bin/bash
# Prints the build number of a package: how many commits lie behind HEAD. It only grows along main, and one commit always gives the same
# number, so a rebuild of a commit is the same version and a newer commit is a higher one. It needs the whole history.
# build-rpm.sh and build-pkg.sh call it when BUILD_NUMBER is "auto".
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
if [[ $(git -C "$here" rev-parse --is-shallow-repository) == true ]]; then
  echo "build-number.sh: the history is shallow, so its commits cannot be counted; run git fetch --unshallow" >&2
  exit 1
fi
git -C "$here" rev-list --count HEAD
