#!/usr/bin/env bash
# Runs a command on a private session bus with a keyring of its own (a throwaway password, nothing real in it), so that a test
# of the token store never touches the user's keyring. Usage: tools/private-keyring.sh cargo test -p atlas-gtk github::secret -- --ignored
set -eu
[ $# -gt 0 ] || { echo "usage: $0 command [arguments]" >&2; exit 2; }
home=$(mktemp -d)
mkdir -m 700 "$home/run" "$home/data"
export XDG_RUNTIME_DIR=$home/run XDG_DATA_HOME=$home/data ATLAS_PRIVATE_KEYRING=1
unset GNOME_KEYRING_CONTROL SSH_AUTH_SOCK WAYLAND_DISPLAY DISPLAY
trap 'rm -rf "$home"' EXIT
dbus-run-session -- bash -c '
  set -eu
  printf "throwaway" | gnome-keyring-daemon --foreground --login --components=secrets >/dev/null &
  daemon=$!
  trap "kill $daemon 2>/dev/null || true" EXIT
  # Asking once starts the secrets service on this bus; wait until the bus name has an owner.
  secret-tool lookup service private-keyring-check >/dev/null 2>&1 || true
  for _ in $(seq 1 50); do
    busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus NameHasOwner s org.freedesktop.secrets 2>/dev/null | grep -q true && break
    sleep 0.1
  done
  "$@"
' bash "$@"
