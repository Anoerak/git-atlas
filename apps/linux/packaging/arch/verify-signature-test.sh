#!/bin/bash
# Tries verify-signature.sh with throwaway keys: what it must accept and what it must refuse. Run: bash verify-signature-test.sh
# It reads and changes nothing outside its own temporary folder.
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
verify="$here/verify-signature.sh"
work=$(mktemp -d)
trap 'for h in "$work"/home-*; do gpgconf --homedir "$h" --kill gpg-agent > /dev/null 2>&1 || true; done; rm -rf "$work"' EXIT

# make_key <name>: a key with no passphrase in its own home; leaves <name>.asc and <name>.fpr in the work folder.
make_key() {
  local home="$work/home-$1"
  mkdir -m 700 "$home"
  gpg --homedir "$home" --batch --no-tty --quiet --passphrase '' --quick-generate-key "$1 <$1@example.invalid>" ed25519 sign never 2> /dev/null
  gpg --homedir "$home" --batch --no-tty --with-colons --list-keys 2> /dev/null | awk -F: '$1 == "fpr" { print $10; exit }' > "$work/$1.fpr"
  gpg --homedir "$home" --batch --no-tty --quiet --export --armor > "$work/$1.asc" 2> /dev/null
}
# sign <name> <file>: writes <file>.<name>.sig
sign() { gpg --homedir "$work/home-$1" --batch --no-tty --quiet --detach-sign --output "$2.$1.sig" "$2" 2> /dev/null; }

make_key signer
make_key other
signer=$(< "$work/signer.fpr")
other=$(< "$work/other.fpr")

printf 'the root file system\n' > "$work/root.tar.gz"
sign signer "$work/root.tar.gz"
sign other "$work/root.tar.gz"
printf 'a different file\n' > "$work/changed.tar.gz"
cat "$work/signer.asc" "$work/other.asc" > "$work/both.asc"
printf 'this is not a key\n' > "$work/garbage.asc"

fails=0 count=0
# expect <exit code> <name> <arguments of verify-signature.sh>
expect() {
  local want=$1 name=$2 got
  shift 2
  bash "$verify" "$@" > /dev/null 2>&1
  got=$?
  count=$((count + 1))
  if [[ $got == "$want" ]]; then echo "ok     $name"; else echo "FAILED $name: exit $got, wanted $want"; fails=$((fails + 1)); fi
}

f="$work/root.tar.gz"
expect 0 "a file signed by the pinned key passes" "$f" "$f.signer.sig" "$work/signer.asc" "$signer"
expect 0 "the fingerprint may be written in lower case" "$f" "$f.signer.sig" "$work/signer.asc" "${signer,,}"
expect 1 "a changed file is refused" "$work/changed.tar.gz" "$f.signer.sig" "$work/signer.asc" "$signer"
expect 1 "a file signed by another key is refused" "$f" "$f.other.sig" "$work/signer.asc" "$signer"
expect 1 "a key file with another key than the pinned one is refused" "$f" "$f.other.sig" "$work/other.asc" "$signer"
expect 1 "a key file with two keys is refused, even with the right one in it" "$f" "$f.signer.sig" "$work/both.asc" "$signer"
expect 1 "a missing signature is refused" "$f" "$work/none.sig" "$work/signer.asc" "$signer"
expect 1 "a key file that is not a key is refused" "$f" "$f.signer.sig" "$work/garbage.asc" "$signer"
expect 2 "a fingerprint that is not 40 hex digits is a usage error" "$f" "$f.signer.sig" "$work/signer.asc" "68B3537F"
expect 2 "missing arguments are a usage error" "$f"

echo "$((count - fails)) of $count passed"
[[ $fails == 0 ]]
