import { build, context } from 'esbuild'
import { mkdirSync, watch, writeFileSync } from 'node:fs'
import * as sass from 'sass'

const production = process.argv.includes('--production')
const watching = process.argv.includes('--watch')

const common = { bundle: true, sourcemap: !production, minify: production, logLevel: 'info' }

const host = {
  ...common,
  entryPoints: ['src/extension.ts'],
  outfile: 'dist/extension.js',
  platform: 'node',
  format: 'cjs',
  target: 'node20',
  external: ['vscode'],
  loader: { '.html': 'text' },
}

const webview = {
  ...common,
  entryPoints: ['src/webview/main.ts'],
  outfile: 'dist/webview/main.js',
  platform: 'browser',
  format: 'iife',
  target: 'es2022',
}

const rebase = { ...webview, entryPoints: ['src/webview/rebase/main.ts'], outfile: 'dist/webview/rebase.js' }

function compileStyles() {
  const result = sass.compile('styles/main.scss', { style: production ? 'compressed' : 'expanded', sourceMap: false })
  mkdirSync('dist/webview', { recursive: true })
  writeFileSync('dist/webview/main.css', result.css)
  console.log('[sass] dist/webview/main.css')
}

compileStyles()

if (watching) {
  for (const options of [host, webview, rebase]) await (await context(options)).watch()
  let timer
  watch('styles', { recursive: true }, () => {
    clearTimeout(timer)
    timer = setTimeout(() => {
      try {
        compileStyles()
      } catch (error) {
        console.error(error.message)
      }
    }, 100)
  })
} else {
  await Promise.all([build(host), build(webview), build(rebase)])
}
