#!/usr/bin/env bash
# Runs every test of the workspace. Where a private session bus and keyring can be made (dbus-run-session, gnome-keyring-daemon, secret-tool
# and busctl are installed) they run on it, so that no test touches the keyring of the user; otherwise they run as they are, as in CI.
# Arguments go to cargo test.
set -euo pipefail
cd "$(dirname "$0")/.."
if command -v dbus-run-session gnome-keyring-daemon secret-tool busctl >/dev/null 2>&1; then
  exec tools/private-keyring.sh cargo test --workspace --locked "$@"
fi
exec cargo test --workspace --locked "$@"
