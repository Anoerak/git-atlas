#!/usr/bin/env bash
# Runs the tests of the VS Code extension with the coverage built into Node and records the result in docs/coverage.json and README.md.
# Only the files the tests load are measured, so the table also says how many source files there are.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$root/coverage/vscode
rm -rf "$out"
mkdir -p "$out"
cd "$root/apps/vscode"
node --disable-warning=ExperimentalWarning --disable-warning=MODULE_TYPELESS_PACKAGE_JSON --test \
  --experimental-test-coverage --test-coverage-include='src/**' \
  --test-reporter=spec --test-reporter-destination=stdout \
  --test-reporter=lcov --test-reporter-destination="$out/lcov.info" \
  "test/**/*.test.ts"
total=$(find src -name '*.ts' ! -name '*.d.ts' | wc -l | tr -d ' ')
python3 -I "$root/tools/coverage/coverage.py" record vscode "$out/lcov.info" --group-regex 'src/([^/]+)/' --tool "Node $(node --version)" --files-total "$total"
