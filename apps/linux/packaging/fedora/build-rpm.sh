#!/bin/bash
# Builds the RPM in a Fedora container with podman (or docker, which the CI runners have; inside a distrobox, the podman of the host), so that the machine needs neither rpm-build
# nor the build libraries; Bazzite has neither. Usage: build-rpm.sh [FEDORA_RELEASE]
#   FEDORA_RELEASE defaults to the VERSION_ID of this machine (Bazzite and Fedora both give their Fedora number).
# It needs the network: it pulls the Fedora image, the build packages and the crates. The RPM and the source RPM land in
# packaging/fedora/out. The RPM is built for the architecture of the machine that runs this.
#   BUILD_NUMBER=auto (or digits) puts the number in the release, git-atlas-0.1.0-1.<number>.fc45, so that a later build upgrades an earlier one.
#   The commit the build is made from goes into the program for its About window (GIT_ATLAS_COMMIT), when this is a git checkout.
set -euo pipefail

here="$(cd "$(dirname "$0")/../.." && pwd)"
source "$here/packaging/container-engine.sh"
find_container_engine || { echo "neither podman nor docker is installed, and there is no host podman to reach through distrobox" >&2; exit 1; }
release=${1:-$(. /etc/os-release && echo "$VERSION_ID")}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
# BUILD_NUMBER, digits or "auto" (the commit count), makes the package newer than the one built from the commit before; without it the
# release is a plain 1.
build=${BUILD_NUMBER:-}
if [[ $build == auto ]]; then build=$(bash "$here/packaging/build-number.sh"); fi
[[ -z $build || $build =~ ^[0-9]+$ ]] || { echo "BUILD_NUMBER must be digits or auto, not '$build'" >&2; exit 2; }
commit=$(bash "$here/packaging/build-commit.sh")
[[ -z $commit || $commit =~ ^[0-9a-f]{7,40}$ ]] || { echo "build-commit.sh printed '$commit', which is not a commit" >&2; exit 2; }
out="$here/packaging/fedora/out"
mkdir -p "$out"
rm -f "$out"/*.rpm

echo "Building git-atlas $version for Fedora $release in a container."
bash "$here/packaging/fedora/make-source.sh" source "$out"

"${ENGINE[@]}" run --rm -e VERSION="$version" -e BUILD_NUMBER="$build" -e GIT_ATLAS_COMMIT="$commit" -v "$(host_path "$out"):/out$RELABEL" "registry.fedoraproject.org/fedora:$release" bash -euc '
  dnf -y install rpm-build cargo rust gcc gettext desktop-file-utils appstream glib2-devel gtk4-devel libadwaita-devel libsoup3-devel libsecret-devel
  mkdir -p ~/rpmbuild/SOURCES ~/rpmbuild/SPECS
  cd /tmp
  tar -xzf "/out/git-atlas-$VERSION.tar.gz"
  (cd "git-atlas-$VERSION/apps/linux" && bash packaging/fedora/make-source.sh vendor ~/rpmbuild/SOURCES)
  cp "/out/git-atlas-$VERSION.tar.gz" ~/rpmbuild/SOURCES/
  cp "git-atlas-$VERSION/apps/linux/packaging/fedora/git-atlas.spec" ~/rpmbuild/SPECS/
  define=()
  if [ -n "$BUILD_NUMBER" ]; then define=(--define "build_number $BUILD_NUMBER"); fi
  if [ -n "$GIT_ATLAS_COMMIT" ]; then define+=(--define "commit_id $GIT_ATLAS_COMMIT"); fi
  rpmbuild -ba "${define[@]}" ~/rpmbuild/SPECS/git-atlas.spec
  cp ~/rpmbuild/RPMS/*/git-atlas-*.rpm ~/rpmbuild/SRPMS/*.rpm /out/
'

echo "Done:"
ls -1 "$out"/*.rpm
