// Bundles the smoke tests with the vscode module replaced by a stub, then runs them against real git.
import { spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { build } from 'esbuild'

const out = mkdtempSync(join(tmpdir(), 'git-atlas-smoke-build-'))
const bundle = join(out, 'smoke.mjs')

try {
  await build({
    entryPoints: [resolve('test/smoke/main.ts')],
    outfile: bundle,
    bundle: true,
    platform: 'node',
    format: 'esm',
    target: 'node24',
    alias: { vscode: resolve('test/smoke/vscode-stub.ts') },
    logLevel: 'warning',
  })
  const result = spawnSync(process.execPath, ['--test', ...process.argv.slice(2), bundle], { stdio: 'inherit' })
  process.exitCode = result.status ?? 1
} finally {
  rmSync(out, { recursive: true, force: true })
}
