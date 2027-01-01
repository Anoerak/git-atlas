#!/bin/bash
# Checks a detached signature: verify-signature.sh <file> <signature> <public key file> <fingerprint>
# It passes only when the key file holds exactly one key, with that fingerprint, and the file was signed by that key or one of its
# subkeys. The key goes into a gpg home of its own, so nothing of the user's gpg is read or changed. alarm-root.sh uses it for the root
# file system of Arch Linux ARM, which comes over plain http: the signature is all there is to trust.
set -euo pipefail

[[ $# == 4 ]] || { echo "usage: verify-signature.sh <file> <signature> <public key file> <fingerprint>" >&2; exit 2; }
file=$1 sig=$2 key=$3 want=${4^^}
[[ $want =~ ^[0-9A-F]{40}$ ]] || { echo "the fingerprint must be 40 hex digits, not '$4'" >&2; exit 2; }

home=$(mktemp -d)
trap 'gpgconf --homedir "$home" --kill gpg-agent > /dev/null 2>&1 || true; rm -rf "$home"' EXIT
run_gpg() { gpg --homedir "$home" --batch --no-tty "$@"; }

run_gpg --quiet --import "$key" > /dev/null 2>&1 || { echo "no key can be read from $key" >&2; exit 1; }
have=$(run_gpg --with-colons --list-keys | awk -F: '$1 == "pub" { pub = 1; next } pub && $1 == "fpr" { print $10; pub = 0 }')
[[ $have == "$want" ]] || { echo "$key does not hold the key $want alone (it holds: ${have:-nothing})" >&2; exit 1; }

# The home holds that one key and no other, so a signature that verifies is the key's or one of its subkeys'.
run_gpg --verify "$sig" "$file" > /dev/null 2>&1 || { echo "the signature $sig is missing, broken or not by $want for $file" >&2; exit 1; }
echo "$file is signed by $want"
