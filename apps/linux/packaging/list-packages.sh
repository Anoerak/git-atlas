#!/bin/bash
# Prints the packages that build-rpm.sh and build-pkg.sh left behind, one path per line, without the source RPM. It fails when either
# kind is missing, so that a release is never made without them. The Release workflow attaches what this prints.
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
shopt -s nullglob
rpms=()
for file in "$here"/packaging/fedora/out/git-atlas-*.rpm; do
  [[ $file == *.src.rpm ]] || rpms+=("$file")
done
pkgs=("$here"/packaging/arch/out/git-atlas-*.pkg.tar.zst)

(( ${#rpms[@]} > 0 )) || { echo "no RPM in packaging/fedora/out" >&2; exit 1; }
(( ${#pkgs[@]} > 0 )) || { echo "no Arch package in packaging/arch/out" >&2; exit 1; }
printf '%s\n' "${rpms[@]}" "${pkgs[@]}"
