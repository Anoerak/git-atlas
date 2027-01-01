#!/bin/bash
# Prints the packages that build-rpm.sh and build-pkg.sh left behind, one path per line, without the source RPM. It fails when either
# kind is missing, so that a release is never made without them. The Release workflow attaches what this prints.
# Usage: list-packages.sh [rpm|pkg]. With "rpm" or "pkg" only that kind is listed and required: the aarch64 job builds the two one after
# the other and attaches each as soon as it is there.
set -euo pipefail

only=${1:-}
[[ -z $only || $only == rpm || $only == pkg ]] || { echo "usage: list-packages.sh [rpm|pkg]" >&2; exit 2; }

here="$(cd "$(dirname "$0")/.." && pwd)"
shopt -s nullglob
rpms=()
for file in "$here"/packaging/fedora/out/git-atlas-*.rpm; do
  [[ $file == *.src.rpm ]] || rpms+=("$file")
done
pkgs=("$here"/packaging/arch/out/git-atlas-*.pkg.tar.zst)

if [[ $only != pkg ]]; then (( ${#rpms[@]} > 0 )) || { echo "no RPM in packaging/fedora/out" >&2; exit 1; }; fi
if [[ $only != rpm ]]; then (( ${#pkgs[@]} > 0 )) || { echo "no Arch package in packaging/arch/out" >&2; exit 1; }; fi
case $only in
  rpm) printf '%s\n' "${rpms[@]}" ;;
  pkg) printf '%s\n' "${pkgs[@]}" ;;
  *) printf '%s\n' "${rpms[@]}" "${pkgs[@]}" ;;
esac
