#!/bin/bash
# Prints the commit HEAD is at, twelve hex digits, for the About window of the program: build-pkg.sh and build-rpm.sh hand it to the
# build as GIT_ATLAS_COMMIT. It prints nothing unless apps/linux is part of a git checkout of its own, so that a source archive that
# happens to be unpacked inside some other repository never names that one's commit.
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
top=$(git -C "$here" rev-parse --show-toplevel 2> /dev/null || true)
[[ -n $top && $top -ef "$here/../.." ]] || exit 0
git -C "$here" rev-parse --short=12 HEAD 2> /dev/null || true
