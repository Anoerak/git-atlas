// node render.mjs <out dir> [file...]: builds the boards, serves them and screenshots each at 1440 x 900.
// Needs project/support.js (the design canvas runtime) next to the built boards.
import { execFileSync, spawn } from 'node:child_process'
import { readdirSync, mkdirSync } from 'node:fs'
import { launchChrome, loadPage, screenshot, setViewport } from './chrome.mjs'

const OUT = process.argv[2]
const only = process.argv.slice(3)
execFileSync('node', ['build.mjs', OUT], { stdio: 'inherit' })
const PORT = 8800 + Math.floor(Math.random() * 150)
const server = spawn('python3', ['-I', '-m', 'http.server', String(PORT), '--directory', `${OUT}/project`], { stdio: 'ignore' })
await new Promise((r) => setTimeout(r, 800))
mkdirSync(`${OUT}/shots`, { recursive: true })
const chrome = await launchChrome()
try {
  await setViewport(chrome, 1440, 900, 1)
  const files = readdirSync(`${OUT}/project`).filter((f) => f.endsWith('.dc.html') && (only.length === 0 || only.some((o) => f.includes(o))))
  for (const f of files) {
    await loadPage(chrome, `http://127.0.0.1:${PORT}/${f}`, "document.querySelector('.board') !== null")
    await new Promise((r) => setTimeout(r, 400))
    await screenshot(chrome, `${OUT}/shots/${f.replace('.dc.html', '.png')}`)
    console.log('shot', f)
  }
} finally {
  await chrome.close()
  server.kill()
}
