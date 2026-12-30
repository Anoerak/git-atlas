#!/bin/bash
# Prints the packages that build-rpm.sh and build-pkg.sh left behind, one path per line, without the source RPM. It fails when either
# kind is missing, so that a release is never made without them. The Release workflow attaches what this prints.
# Usage: list-packages.sh [rpm]. With "rpm" only the RPM is listed and required: the aarch64 runner builds no Arch package, since the
# official Arch image is for x86_64 only.
set -euo pipefail

only=${1:-}
[[ -z $only || $only == rpm ]] || { echo "usage: list-packages.sh [rpm]" >&2; exit 2; }

here="$(cd "$(dirname "$0")/.." && pwd)"
shopt -s nullglob
rpms=()
for file in "$here"/packaging/fedora/out/git-atlas-*.rpm; do
  [[ $file == *.src.rpm ]] || rpms+=("$file")
done
pkgs=("$here"/packaging/arch/out/git-atlas-*.pkg.tar.zst)

(( ${#rpms[@]} > 0 )) || { echo "no RPM in packaging/fedora/out" >&2; exit 1; }
if [[ $only == rpm ]]; then printf '%s\n' "${rpms[@]}"; exit 0; fi
(( ${#pkgs[@]} > 0 )) || { echo "no Arch package in packaging/arch/out" >&2; exit 1; }
printf '%s\n' "${rpms[@]}" "${pkgs[@]}"
