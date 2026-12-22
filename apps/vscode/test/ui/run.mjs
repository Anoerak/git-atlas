// Starts the UI harness: node test/ui/run.mjs   (PORT and REPO are optional; REPO skips the invented repository)
import { spawn } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { build } from 'esbuild'

const out = mkdtempSync(join(tmpdir(), 'git-atlas-ui-build-'))
const bundle = join(out, 'server.mjs')

await build({
  entryPoints: [resolve('test/ui/server.ts')],
  outfile: bundle,
  bundle: true,
  platform: 'node',
  format: 'esm',
  target: 'node24',
  loader: { '.html': 'text' },
  alias: { vscode: resolve('test/smoke/vscode-stub.ts') },
  logLevel: 'warning',
})

const child = spawn(process.execPath, [bundle], { stdio: 'inherit' })
const stop = () => {
  child.kill()
  rmSync(out, { recursive: true, force: true })
}
process.on('SIGINT', stop)
process.on('SIGTERM', stop)
child.on('exit', (code) => {
  rmSync(out, { recursive: true, force: true })
  process.exit(code ?? 0)
})
