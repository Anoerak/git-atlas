#!/bin/bash
# Installs the RPM of packaging/fedora/out for the whole machine, and removes the user install (make linux-install) that it replaces.
# Usage: install-rpm.sh [--keep-user-install]
#   Bazzite and the other image based Fedoras (/run/ostree-booted): the RPM is layered into the system image with rpm-ostree, which an
#   older layered git-atlas does not get in the way of, and it is used after a reboot (this script does not reboot).
#   Fedora Workstation and the rest: dnf install, used at once.
# Inside a distrobox the host does the installing, through distrobox-host-exec. sudo asks for the password here, so this is not run
# behind a spinner. make linux-rpm-install builds the RPM first.
set -euo pipefail

here="$(cd "$(dirname "$0")/../.." && pwd)"
keep_user=no
for arg in "$@"; do
  case $arg in
    --keep-user-install) keep_user=yes ;;
    *) echo "usage: install-rpm.sh [--keep-user-install]" >&2; exit 2 ;;
  esac
done

rpm=$(ls -t "$here"/packaging/fedora/out/git-atlas-*.rpm 2> /dev/null | grep -v '\.src\.rpm$' | head -1 || true)
[[ -n $rpm ]] || { echo "no RPM in packaging/fedora/out, run: make linux-rpm" >&2; exit 1; }
# The host sees a distrobox's view of its own files under /run/host.
rpm=${rpm#/run/host}

host=()
if [[ -e /run/.containerenv ]] && command -v distrobox-host-exec > /dev/null; then host=(distrobox-host-exec); fi
as_root=()
if [[ $EUID -ne 0 ]]; then as_root=(sudo); fi

echo "Installing $(basename "$rpm")."
if "${host[@]}" test -e /run/ostree-booted; then
  if "${host[@]}" rpm-ostree status 2> /dev/null | grep -qw 'git-atlas'; then
    # Already layered, or waiting for a reboot: replace it in one transaction.
    "${host[@]}" "${as_root[@]}" rpm-ostree uninstall git-atlas --install "$rpm"
  else
    "${host[@]}" "${as_root[@]}" rpm-ostree install "$rpm"
  fi
  needs_reboot=yes
elif "${host[@]}" command -v dnf > /dev/null; then
  "${host[@]}" "${as_root[@]}" dnf install -y "$rpm"
  needs_reboot=no
else
  echo "Neither rpm-ostree nor dnf found: this is not a Fedora system. Install $rpm by hand." >&2
  exit 1
fi

if [[ $keep_user == no ]]; then bash "$here/tools/uninstall-user.sh"; fi
if [[ $needs_reboot == yes ]]; then
  echo "Done. Git Atlas is in the next system image: reboot to use it (systemctl reboot)."
else
  echo "Done. Git Atlas is installed."
fi
