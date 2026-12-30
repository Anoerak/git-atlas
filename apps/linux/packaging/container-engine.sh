#!/bin/bash
# Sourced by build-rpm.sh and build-pkg.sh, which build in a container. find_container_engine sets ENGINE (a command, as an array) and
# RELABEL (podman's SELinux relabelling of a mount), and fails when there is nothing to build in. In order: podman, docker, and, inside a
# distrobox (which has neither), the podman of the host through distrobox-host-exec. Nothing has to be installed or set up for that.

find_container_engine() {
  ENGINE=() RELABEL=""
  if command -v podman > /dev/null; then
    ENGINE=(podman)
  elif command -v docker > /dev/null; then
    ENGINE=(docker)
  elif command -v distrobox-host-exec > /dev/null && distrobox-host-exec podman --version > /dev/null 2>&1; then
    ENGINE=(distrobox-host-exec podman)
  else
    return 1
  fi
  if [[ ${ENGINE[${#ENGINE[@]}-1]} == podman ]]; then RELABEL=":Z"; fi
}

# A path as the engine sees it. A distrobox shows the root of the host under /run/host, which the host's podman cannot mount.
host_path() {
  if [[ ${ENGINE[0]} == distrobox-host-exec ]]; then echo "${1#/run/host}"; else echo "$1"; fi
}
