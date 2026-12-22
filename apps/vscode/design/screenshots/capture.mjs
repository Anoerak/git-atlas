import { execFileSync } from 'node:child_process'
import { mkdirSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { evaluate, launchChrome, loadPage, screenshot, setViewport } from './chrome.mjs'
import { PAGE_HELPERS } from './page-helpers.mjs'
import { abortRebase, seedHealth, seedReflog, seedStoppedRebase } from './seed-extra.mjs'

// Needs the browser harness running (npm run ui) on a seeded repository.
const URL = process.env.HARNESS ?? 'http://localhost:4377/'
const REPO = process.env.REPO
const OUT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'media', 'screenshots')
const SIDEBAR = { width: 420, height: 800, scale: 2 }
const WIDE = { width: 1280, height: 800, scale: 1.5 }

const SHOTS = [
  { name: 'graph-sidebar', size: SIDEBAR, drive: '' },
  { name: 'graph-editor', size: WIDE, drive: '' },
  { name: 'search', size: WIDE, drive: `await ga.search('limiter', 'content'); await ga.hit(1)` },
  { name: 'settings', size: WIDE, drive: `document.querySelector('[data-action="toggle-settings"]').click(); await new Promise((r) => setTimeout(r, 400))` },
  { name: 'changes', size: SIDEBAR, drive: `await ga.tab('Changes')` },
  // The harness answers as Copilot would, so the button fills the box.
  { name: 'commit-message', size: SIDEBAR, drive: `await ga.tab('Changes'); document.querySelector('[data-action="write-message"]').click(); await ga.wait(1800)` },
  { name: 'compare', size: WIDE, drive: `await ga.menu('main', 'Compare with')` },
  { name: 'release-notes', size: WIDE, drive: `await ga.menu('main', 'Compare with'); await ga.press('compare-notes')` },
  // The seeded repository has staged files, which block a merge commit; unstage them so the dialog shows the usual flow.
  { name: 'merge-preview', size: WIDE, before: () => execFileSync('git', ['-C', REPO, 'reset', '-q']), drive: `await ga.menu('main', 'Merge into')` },
  { name: 'commit-card', size: WIDE, drive: `await ga.hover('Merge pull request #418')` },
  { name: 'where-did-this-go', size: WIDE, drive: `await ga.rowMenu('Fix off-by-one', 'Where did this go?')` },
  { name: 'cherry-pick', size: WIDE, drive: `await ga.rowMenu('Expose rate-limit headers', 'Cherry-pick onto branch', 'main')` },
  { name: 'reflog', size: WIDE, before: () => seedReflog(REPO), drive: `await ga.tool('Reflog')` },
  {
    name: 'branch-health',
    size: WIDE,
    before: () => seedHealth(REPO),
    drive: `await ga.tool('Branch health'); for (const name of ['fix/pagination-offset', 'feature/oauth-device-flow']) document.querySelector('[data-name="refs/heads/' + name + '"] input').click(); await ga.wait(400)`,
  },
  // The pull request pages are part of the same page; the harness hub holds invented pull requests and notifications.
  {
    name: 'pull-requests',
    size: WIDE,
    drive: `document.querySelector('.ui-modes [data-page="prs"]').click(); await ga.wait(600); [...document.querySelectorAll('#prs-rows [data-id]')].find((row) => row.textContent.includes('#421')).click(); await ga.wait(500)`,
  },
  // The page of one pull request: its conversation, then its files with a review thread under a line.
  {
    name: 'pull-request-page',
    size: WIDE,
    drive: `document.querySelector('.ui-modes [data-page="prs"]').click(); await ga.wait(600); [...document.querySelectorAll('#prs-rows [data-id]')].find((row) => row.textContent.includes('#421')).click(); await ga.wait(500); [...document.querySelectorAll('#prs-inspector button')].find((b) => b.textContent.includes('Open conversation')).click(); await ga.wait(1300); document.getElementById('prp-body').scrollTop = 400; await ga.wait(200)`,
  },
  {
    name: 'pull-request-files',
    size: WIDE,
    drive: `document.querySelector('.ui-modes [data-page="prs"]').click(); await ga.wait(600); [...document.querySelectorAll('#prs-rows [data-id]')].find((row) => row.textContent.includes('#421')).click(); await ga.wait(500); [...document.querySelectorAll('#prs-inspector button')].find((b) => b.textContent.includes('Open conversation')).click(); await ga.wait(1000); document.querySelector('.ui-prp__tab[data-tab="files"]').click(); await ga.wait(1200); document.querySelector('[data-action="prp-diff-mode"][data-mode="split"]').click(); await ga.wait(400)`,
  },
  {
    name: 'inbox',
    size: WIDE,
    drive: `document.querySelector('.ui-modes [data-page="inbox"]').click(); await ga.wait(700)`,
  },
  // Last, because the view options stay saved for the harness workspace.
  { name: 'simplify', size: WIDE, drive: `await ga.view('Collapse plain commits', 'Date separators')` },
  // The rebase editor is its own page. A reword and a squash show the result panel and the conflict check.
  {
    name: 'rebase-editor',
    size: WIDE,
    url: `${URL}rebase?onto=main`,
    ready: `document.querySelectorAll('.ui-rb-row').length > 0`,
    drive: `
      const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
      const rows = () => document.querySelectorAll('.ui-rb-row')
      const pick = async (at, action) => { rows()[at].querySelector('.ui-rb-action').click(); await wait(250); document.querySelector('[data-value="' + action + '"]').click(); await wait(350) }
      await wait(1500)
      await pick(0, 'reword')
      await pick(4, 'squash')
      rows()[4].click()
      await wait(1200)`,
  },
  // A rebase that stopped, in the Changes tab. Last, because it needs the repository in the middle of one.
  {
    name: 'rebase-stopped',
    size: SIDEBAR,
    before: () => seedStoppedRebase(REPO),
    after: () => abortRebase(REPO),
    drive: `await ga.tab('Changes')`,
  },
  // Last, because the list or tree choice stays saved for the harness workspace; the reset puts it back.
  {
    name: 'file-tree',
    size: SIDEBAR,
    drive: `await ga.tab('Changes'); document.querySelector('[aria-label="Tree view"]').click(); await ga.wait(500); document.querySelector('[data-dir-key="changed|docs/"]').click(); await ga.wait(500)`,
    after: () => execFileSync('curl', ['-s', `${URL}__reset`]),
  },
]

async function take(chrome, shot) {
  shot.before?.()
  await setViewport(chrome, shot.size.width, shot.size.height, shot.size.scale)
  await loadPage(chrome, shot.url ?? URL, shot.ready ?? 'document.querySelectorAll("[role=option]").length > 5')
  if (!shot.url) await evaluate(chrome, PAGE_HELPERS)
  if (shot.drive) await evaluate(chrome, `(async () => { ${shot.drive} })()`)
  await screenshot(chrome, join(OUT, `${shot.name}.png`))
  shot.after?.()
  console.log(`wrote ${shot.name}.png`)
}

if (!REPO) throw new Error('Set REPO to the harness repository folder (it is unstaged before the merge screenshot)')
mkdirSync(OUT, { recursive: true })
const chrome = await launchChrome()
try {
  await chrome.send('Page.enable')
  // ONLY=inbox,pull-requests retakes just those, so a small change does not rewrite every picture.
  const only = process.env.ONLY?.split(',')
  for (const shot of SHOTS) if (!only || only.includes(shot.name)) await take(chrome, shot)
} finally {
  await chrome.close()
}
