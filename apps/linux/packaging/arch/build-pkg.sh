#!/bin/bash
# Builds the Arch package into packaging/arch/out. Usage: build-pkg.sh [--container]
#   On Arch, where makepkg exists, it runs makepkg here, for the architecture of this machine; the build files go to out/build and are
#   removed. Without makepkg (a CI runner, a Fedora laptop) it builds in an Arch container with podman or docker, which needs the
#   network for the image, the build packages and the crates; the official Arch image is x86_64, so that is the package then.
#   --container forces the container, to try that route on Arch.
# The package is always .pkg.tar.zst, whatever PKGEXT the machine's makepkg.conf says. makepkg does not install anything here: the
# packages named in the PKGBUILD have to be there already.
# BUILD_NUMBER=auto (or digits) puts the number in the release, git-atlas-0.1.0-1.<number>, so that a later build upgrades an earlier one.
# The commit the build is made from goes into the program for its About window (GIT_ATLAS_COMMIT), when this is a git checkout.
set -euo pipefail

here="$(cd "$(dirname "$0")/../.." && pwd)"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
# BUILD_NUMBER, digits or "auto" (the commit count), makes the package newer than the one built from the commit before; without it the
# release is a plain 1.
build=${BUILD_NUMBER:-}
if [[ $build == auto ]]; then build=$(bash "$here/packaging/build-number.sh"); fi
[[ -z $build || $build =~ ^[0-9]+$ ]] || { echo "BUILD_NUMBER must be digits or auto, not '$build'" >&2; exit 2; }
commit=$(bash "$here/packaging/build-commit.sh")
[[ -z $commit || $commit =~ ^[0-9a-f]{7,40}$ ]] || { echo "build-commit.sh printed '$commit', which is not a commit" >&2; exit 2; }
out="$here/packaging/arch/out"
mkdir -p "$out"
rm -f "$out"/*.pkg.tar.*

if [[ ${1:-} != --container ]] && command -v makepkg > /dev/null; then
  echo "Building git-atlas $version with makepkg."
  (cd "$here/packaging/arch" && BUILD_NUMBER="$build" GIT_ATLAS_COMMIT="$commit" PKGDEST="$out" BUILDDIR="$out/build" PKGEXT=.pkg.tar.zst makepkg --noconfirm -f)
  rm -rf "$out/build"
  echo "Done:"
  ls -1 "$out"/*.pkg.tar.zst
  exit 0
fi

source "$here/packaging/container-engine.sh"
find_container_engine || { echo "no makepkg, and neither podman nor docker is installed, and there is no host podman to reach through distrobox" >&2; exit 1; }

echo "Building git-atlas $version for Arch in a container."
bash "$here/packaging/fedora/make-source.sh" source "$out"

script=$(cat << 'EOF'
set -eu
cd /tmp
tar -xzf "/out/git-atlas-$VERSION.tar.gz"
cd "git-atlas-$VERSION/apps/linux"
# The packages the PKGBUILD names, so that this list cannot drift from it; rust provides cargo.
deps=$(bash -c 'source packaging/arch/PKGBUILD; printf "%s\n" "${depends[@]}" "${makedepends[@]}"' | grep -vx cargo)
pacman -Syu --noconfirm --needed base-devel rust $deps
# makepkg refuses to run as root.
useradd -m builder
chown -R builder "/tmp/git-atlas-$VERSION"
install -d -o builder /tmp/pkgdest /tmp/build
su builder -c "cd /tmp/git-atlas-$VERSION/apps/linux/packaging/arch && BUILD_NUMBER=$BUILD_NUMBER GIT_ATLAS_COMMIT=$GIT_ATLAS_COMMIT PKGDEST=/tmp/pkgdest BUILDDIR=/tmp/build PKGEXT=.pkg.tar.zst makepkg --noconfirm -f"
cp /tmp/pkgdest/*.pkg.tar.zst /out/
EOF
)

"${ENGINE[@]}" run --rm -e VERSION="$version" -e BUILD_NUMBER="$build" -e GIT_ATLAS_COMMIT="$commit" -v "$(host_path "$out"):/out$RELABEL" docker.io/library/archlinux:latest bash -euc "$script"

echo "Done:"
ls -1 "$out"/*.pkg.tar.zst
