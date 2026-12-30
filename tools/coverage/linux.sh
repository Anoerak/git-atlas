#!/usr/bin/env bash
# Runs the tests of the Linux crates with LLVM source-based coverage and records the result in docs/coverage.json and README.md.
# Needs llvm-cov and llvm-profdata: the llvm-tools component of rustup, or the llvm package of the distribution, in the version of
# the Rust compiler or newer. `linux.sh --available` only says whether they are there (exit 0 or 1).
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
app=$root/apps/linux
out=$root/coverage/linux

llvm_cov=
llvm_profdata=
find_tools() {
  local bin
  bin=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin
  if [ -x "$bin/llvm-cov" ] && [ -x "$bin/llvm-profdata" ]; then
    llvm_cov=$bin/llvm-cov
    llvm_profdata=$bin/llvm-profdata
  else
    llvm_cov=$(command -v llvm-cov || true)
    llvm_profdata=$(command -v llvm-profdata || true)
  fi
  [ -n "$llvm_cov" ] && [ -n "$llvm_profdata" ]
}

if [ "${1:-}" = --available ]; then
  find_tools
  exit
fi
find_tools || { echo "needs llvm-cov and llvm-profdata: run 'rustup component add llvm-tools' or install your distribution's llvm package" >&2; exit 1; }

rm -rf "$out"
mkdir -p "$out/prof"
# A build of its own, so that the instrumented objects do not replace the ones of a normal build.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$app/target}/coverage"
export RUSTFLAGS="${RUSTFLAGS:-} -C instrument-coverage"
export LLVM_PROFILE_FILE="$out/prof/%p-%m.profraw"
# No test opens a browser: the opens are written to this file.
export GIT_ATLAS_OPEN_LOG="${GIT_ATLAS_OPEN_LOG:-$out/open.log}"

cd "$app"
# On a machine with a desktop the tests run on a private session bus and keyring, so that they never touch the user's own.
tools/test-all.sh

objects=()
while IFS= read -r exe; do
  if [ ${#objects[@]} -eq 0 ]; then objects+=("$exe"); else objects+=(-object "$exe"); fi
done < <(cargo test --workspace --locked --no-run --message-format=json | python3 -I -c '
import json, sys
seen = []
for line in sys.stdin:
    try:
        exe = json.loads(line).get("executable")
    except ValueError:
        continue
    if exe and exe not in seen:
        seen.append(exe)
print("\n".join(seen))')

"$llvm_profdata" merge -sparse "$out"/prof/*.profraw -o "$out/all.profdata"
"$llvm_cov" export -format=lcov -instr-profile="$out/all.profdata" \
  --ignore-filename-regex='(/\.cargo/|/rustc/|/target/|/tests/)' "${objects[@]}" > "$out/lcov.info"
python3 -I "$root/tools/coverage/coverage.py" record linux "$out/lcov.info" --only-under "$app/crates/" --group-regex 'crates/([^/]+)/' --tool "$(rustc --version | cut -d' ' -f1,2), LLVM $("$llvm_cov" --version | sed -n 's/.*LLVM version \([0-9.]*\).*/\1/p')"
