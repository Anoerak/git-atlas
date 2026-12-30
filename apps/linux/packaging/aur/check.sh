#!/bin/bash
# Fails when the AUR recipe describes another package than the one CI builds (../arch/PKGBUILD), or is not at the version of Cargo.toml.
# The two recipes cannot share their lists, since the AUR wants a recipe that stands alone. Both are plain assignments up to the
# functions, so sourcing them builds nothing. The release and the source differ on purpose, and are not compared.
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"

fields() {
  (
    startdir="$1/.."
    # shellcheck disable=SC1091
    source "$1/PKGBUILD"
    for name in pkgname arch license pkgdesc url depends makedepends optdepends options; do
      declare -p "$name" 2> /dev/null || echo "$name is not set"
    done
  )
}

status=0
if ! diff <(fields "$here/arch") <(fields "$here/aur") > /dev/null; then
  echo "packaging/aur/PKGBUILD and packaging/arch/PKGBUILD differ (< arch, > aur):" >&2
  diff <(fields "$here/arch") <(fields "$here/aur") >&2 || true
  status=1
fi

built=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../Cargo.toml" | head -1)
aur=$(source "$here/aur/PKGBUILD" && echo "$pkgver")
if [[ $aur != "$built" ]]; then
  echo "packaging/aur/PKGBUILD has pkgver $aur but Cargo.toml says $built" >&2
  status=1
fi
exit $status
