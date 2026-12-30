#!/usr/bin/env bash
# Runs the tests of the macOS Kit with the coverage of SwiftPM and records the result in docs/coverage.json and README.md.
# macOS only: it needs swift and xcrun.
set -euo pipefail
[ "$(uname -s)" = Darwin ] || { echo "needs macOS" >&2; exit 1; }
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$root/coverage/macos
rm -rf "$out"
mkdir -p "$out"
cd "$root/apps/macos/GitAtlasKit"
swift test --enable-code-coverage
bin=$(swift build --show-bin-path)
bundle=$(find "$bin" -maxdepth 1 -name '*PackageTests.xctest' | head -n 1)
[ -n "$bundle" ] || { echo "no test bundle in $bin" >&2; exit 1; }
xcrun llvm-cov export -format=lcov -instr-profile="$bin/codecov/default.profdata" \
  -ignore-filename-regex='(/\.build/|/Tests/)' "$bundle/Contents/MacOS/$(basename "$bundle" .xctest)" > "$out/lcov.info"
python3 -I "$root/tools/coverage/coverage.py" record macos "$out/lcov.info" --tool "$(swift --version 2>&1 | head -n 1 | sed 's/ (.*//')"
