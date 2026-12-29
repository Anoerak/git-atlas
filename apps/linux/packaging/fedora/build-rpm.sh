#!/bin/bash
# Builds the RPM in a Fedora container with podman (or docker, which the CI runners have), so that the machine needs neither rpm-build
# nor the build libraries; Bazzite has neither. Usage: build-rpm.sh [FEDORA_RELEASE]
#   FEDORA_RELEASE defaults to the VERSION_ID of this machine (Bazzite and Fedora both give their Fedora number).
# It needs the network: it pulls the Fedora image, the build packages and the crates. The RPM and the source RPM land in
# packaging/fedora/out. The RPM is built for the architecture of the machine that runs this.
set -euo pipefail

engine=$(command -v podman || command -v docker) || { echo "neither podman nor docker is installed" >&2; exit 1; }
# SELinux relabelling of the mount is podman's; docker on a runner has no use for it.
relabel=""
if [[ $engine == *podman ]]; then relabel=":Z"; fi
here="$(cd "$(dirname "$0")/../.." && pwd)"
release=${1:-$(. /etc/os-release && echo "$VERSION_ID")}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
out="$here/packaging/fedora/out"
mkdir -p "$out"
rm -f "$out"/*.rpm

echo "Building git-atlas $version for Fedora $release in a container."
bash "$here/packaging/fedora/make-source.sh" source "$out"

"$engine" run --rm -e VERSION="$version" -v "$out:/out$relabel" "registry.fedoraproject.org/fedora:$release" bash -euc '
  dnf -y install rpm-build cargo rust gcc gettext desktop-file-utils appstream glib2-devel gtk4-devel libadwaita-devel libsoup3-devel libsecret-devel
  mkdir -p ~/rpmbuild/SOURCES ~/rpmbuild/SPECS
  cd /tmp
  tar -xzf "/out/git-atlas-$VERSION.tar.gz"
  (cd "git-atlas-$VERSION/apps/linux" && bash packaging/fedora/make-source.sh vendor ~/rpmbuild/SOURCES)
  cp "/out/git-atlas-$VERSION.tar.gz" ~/rpmbuild/SOURCES/
  cp "git-atlas-$VERSION/apps/linux/packaging/fedora/git-atlas.spec" ~/rpmbuild/SPECS/
  rpmbuild -ba ~/rpmbuild/SPECS/git-atlas.spec
  cp ~/rpmbuild/RPMS/*/git-atlas-*.rpm ~/rpmbuild/SRPMS/*.rpm /out/
'

echo "Done:"
ls -1 "$out"/*.rpm
