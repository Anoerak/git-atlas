#!/bin/bash
# Makes the container image that build-pkg.sh builds the aarch64 package in, and prints its name. The official Arch image is for x86_64
# only, and Arch Linux ARM publishes no image, only a root file system (a tarball) with a detached signature. This downloads both,
# checks the signature with verify-signature.sh against the build system key of Arch Linux ARM (archlinuxarm-build.asc, pinned by the
# fingerprint below, which archlinuxarm.org/about/package-signing lists too) and only then imports the file as an image.
# The download is plain http because the certificate of the server does not verify: the signature is trusted, not the wire.
# The file is always "latest", so the image is named after its signature; an image made from the same file is kept and used again.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
base=http://os.archlinuxarm.org/os
file=ArchLinuxARM-aarch64-latest.tar.gz
fingerprint=68B3537F39A313B3E574D06777193F152BDBE6A6

source "$here/../container-engine.sh"
find_container_engine || { echo "neither podman nor docker is installed, and there is no host podman to reach through distrobox" >&2; exit 1; }

# Under out/, which the user's home shares with a distrobox; build-pkg.sh leaves this folder alone.
work="$here/out/root"
rm -rf "$work"
mkdir -p "$work"
trap 'rm -rf "$work"' EXIT
# fetch <file> <seconds allowed>
fetch() {
  curl --fail --silent --show-error --location --retry 3 --proto '=http,https' --proto-redir '=http,https' \
    --max-filesize 3000000000 --max-time "$2" --output "$work/$1" "$base/$1"
}

fetch "$file.sig" 60
image="git-atlas-alarm-root:$(sha256sum "$work/$file.sig" | cut -c1-16)"
if "${ENGINE[@]}" image inspect "$image" > /dev/null 2>&1; then echo "$image"; exit 0; fi

echo "Downloading the root file system of Arch Linux ARM." >&2
fetch "$file" 1800
bash "$here/verify-signature.sh" "$work/$file" "$work/$file.sig" "$here/archlinuxarm-build.asc" "$fingerprint" >&2
"${ENGINE[@]}" import "$(host_path "$work/$file")" "$image" >&2
echo "$image"
