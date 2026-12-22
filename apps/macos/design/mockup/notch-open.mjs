import { ic, menuBar, notchShape, scene, board, callout, stIcon, ciIcon, avatar, hwNotch, title } from './desktop.mjs'
import { graphRows } from './graph-rows.mjs'
import { PRS, AUTHORS } from './data-prs.mjs'
import { WIP, COMMITS } from './data.mjs'
import { specs } from './specs.mjs'

const W = 680
const IN = W - 18

// Flanks sit left and right of the camera housing; the 220 pt in the middle stays empty.
const flanks = (left, right) => `<div class="hd"><div class="fl" style="flex:1">${left}</div><div class="cam"></div><div class="fl r" style="flex:1">${right}</div></div>`
const branch = '<span class="bgx2" style="background:#0a84ff;border-color:#0a84ff;color:#fff;height:20px;font-size:12px">' + ic('branch') + 'feature/rate-limiter</span><span class="nb" style="padding:0 2px"><b style="color:#81b88b">↑2</b></span>'
const tools = `<button class="nb" aria-label="Fetch all">${ic('sync')}</button><button class="nb" aria-label="Pull">${ic('down')}</button><button class="nb on" aria-label="Push 2 commits">${ic('up')}<b>2</b></button><button class="nb" aria-label="Open the window">${ic('window')}</button><button class="nb" aria-label="Settings">${ic('gear')}</button>`

const tabs = (on) => {
  const t = (id, label, count, cls = '') => `<button class="${on === id ? 'on' : ''}">${label}${count ? `<i class="${cls}">${count}</i>` : ''}</button>`
  return `<div style="display:flex;align-items:center;padding:2px 6px 6px;gap:8px"><div class="sg">${t('graph', 'Graph')}${t('changes', 'Changes', 6)}${t('prs', 'Pull requests', 3, 'w')}${t('inbox', 'Inbox', 4)}</div><span class="sp"></span><button class="nb" aria-label="Search">${ic('search')}</button><button class="nb" aria-label="Filter branches">${ic('filter')}</button></div>`
}

const status = (html) => `<div class="stl" style="padding:0 10px;height:24px">${html}</div>`
const sdot = '<i></i>'

export function openPanel(tab, h, content, statusLine, foot, w = W) {
  const body = `${flanks(branch, tools)}${status(statusLine)}${tabs(tab)}<div style="margin:0 0 0">${content}</div><div class="nt-ft">${foot}</div>`
  return notchShape(w, h, { body, er: 9, br: 24 })
}

export function graphBoard() {
  const panel = openPanel('graph', 380, `<div class="nt-tbl">${graphRows({ count: 9, H: 27, sel: 'r5' })}</div>`,
    '<b>harbor-api</b>' + sdot + '6 changes' + sdot + 'PR <b>#421</b> <span class="c-waiting">waiting for review</span>' + sdot + '<span class="k-running">checks running 3 of 5</span>' + sdot + 'fetched 2 min ago',
    '<span class="mono tx3">3f9a2c1</span><span>Expose rate-limit headers on 429 responses</span><span class="sp"></span><span class="tx3">↑↓ move  ·  ⏎ open in window  ·  P pin  ·  esc close</span>')
  const caps = callout(1, '<b>Status line first.</b> Repository, working changes, the open pull request and its checks, and when it last fetched.', 40, 140, 300)
    + callout(2, '<b>The camera stays empty.</b> Branch on the left, sync actions on the right, the 220 pt in the middle is never used.', 40, 240, 300)
    + callout(3, '<b>Same table as Git Atlas.</b> Lanes, badges, subject, author, age. Selection follows the keyboard.', 40, 340, 300)
    + callout(4, '<b>Opens on hover</b> after 300 ms or on a click on the notch, closes when the pointer leaves.', 1120, 140, 290)
  return board(scene(900, `${menuBar({ badge: true })}${hwNotch()}${panel}${caps}${title('Open: Graph', 'The Git Atlas graph for the repository you are in, shown below the notch', 480)}${specs(580, [
    ['Size and behaviour', '680 × 380 pt, grown out of the 220 × 38 pt camera housing. Opens after the pointer rests on the notch for 300 ms or on a click, closes 400 ms after the pointer leaves. A click pins it open. Esc closes.'],
    ['Where the numbers come from', 'The log uses the arguments of the VS Code extension (core/git/log-args.ts): 200 commits first, more on scroll. The status line reads <code>git status --porcelain=v2 --branch</code>. File events under .git and the work tree refresh it, so there is no timer.'],
    ['Which repository', 'The last one used in the app, or the one a widget or notification opened. The branch badge is the picker. Following the editor window in front needs the Accessibility permission, so it is not in version 1.'],
  ])}`))
}

const fileRow = ([st, path, a, d]) => {
  const cut = path.lastIndexOf('/')
  return `<div class="cf"><span class="cf-s s-${st}">${st}</span><span>${path.slice(cut + 1)}</span><span class="tx3">${path.slice(0, cut + 1)}</span><span class="sp"></span><span class="mono tx3" style="font-size:11px"><span style="color:#81b88b">${a ? '+' + a : ''}</span> <span style="color:#e2736b">${d ? '−' + d : ''}</span></span></div>`
}
const grp = (title, n, rows) => `<div class="cf-h">${ic('chev-d')}${title}<i>${n}</i></div>${rows.map(fileRow).join('')}`

export function changesBoard() {
  const content = `<div class="nt-tbl" style="display:flex;gap:10px;padding:0 6px"><div style="flex:1.1;min-width:0">${grp('Staged', 2, WIP.staged)}${grp('Changes', 3, WIP.changed)}${grp('Untracked', 1, WIP.untracked)}</div>
<div style="flex:.9;display:flex;flex-direction:column;gap:8px;padding-top:4px"><div class="cm-ta">Expose Retry-After and X-RateLimit-Reset on 429 responses<small>Committing to feature/rate-limiter</small></div>
<div style="display:flex;gap:8px;align-items:center"><button class="bt pri">${ic('check')}Commit 2 staged</button><button class="bt">${ic('stash')}Stash</button><span class="sp"></span><span class="tx3" style="font-size:11.5px">⌘↵</span></div>
<div class="tx3" style="font-size:11.5px;display:flex;align-items:center;gap:6px"><span class="cm-ck"></span>Amend previous commit (3f9a2c1)</div></div></div>`
  const panel = openPanel('changes', 366, content, '<b>harbor-api</b>' + sdot + '<b>6 changes</b>: 2 staged, 3 not staged, 1 untracked' + sdot + 'no hooks running', '<span class="tx3">S stage  ·  U unstage  ·  ⌘↵ commit  ·  ⌘⌫ discard</span>')
  const caps = callout(1, '<b>Commit without leaving the app you are in.</b> The same box as Git Atlas, with Amend and Stash.', 40, 150, 300)
    + callout(2, '<b>The commit button names what it does</b>: how many files are staged and the branch they go to.', 1120, 150, 290)
  return board(scene(900, `${menuBar({ badge: true })}${hwNotch()}${panel}${caps}${title('Open: Changes', 'Working changes and the commit box', 460)}${specs(560, [
    ['Staging and committing', 'Stage and unstage run <code>git add</code> and <code>git restore --staged</code>; the message goes to <code>git commit -F -</code>. Hook output shows in the status line while a hook runs, so a slow hook never looks like a frozen button.'],
    ['Nothing destructive in one key', 'Discard asks first and names the files. Amend and Stash behave as in Git Atlas. A merge or rebase in progress replaces the commit box with the conflict list.'],
    ['Same state as the window', 'The notch and the window read one model. Staging a file here moves it in the window at once; there is no second copy.'],
  ])}`))
}

const prRow = (p) => `<div class="pr-r"><span class="pr-i">${stIcon(p.state)}</span><span class="mono tx3 pr-n">#${p.n}</span><span class="pr-t">${p.title}</span><span class="pr-rp tx2">${p.repo}</span>${avatar(p.who)}<span class="pr-c k-${p.ci}">${ciIcon(p.ci)}${p.ci === 'none' ? '' : p.ciText.replace(' of ', '/').replace(' running', '').replace(' passed', '').replace(' failed', ' failed')}</span><span class="gr-d">${p.min < 60 ? p.min + 'm' : p.min < 1440 ? Math.round(p.min / 60) + 'h' : Math.round(p.min / 1440) + 'd'}</span></div>`
const sec = (t, n, tone = '') => `<div class="pr-h">${ic('chev-d')}${t}<i class="${tone}">${n}</i></div>`

export function prsBoard() {
  const mine = PRS.filter((p) => p.sec === 'mine').sort((a, b) => a.min - b.min)
  const review = PRS.filter((p) => p.sec === 'review').sort((a, b) => a.min - b.min)
  const content = `<div class="nt-tbl">${sec('Waiting for my review', 3, 'w')}${review.map(prRow).join('')}${sec('My pull requests', 3)}${mine.map(prRow).join('')}</div>`
  const panel = openPanel('prs', 352, content, '<b>3 pull requests need you</b>' + sdot + '<span class="k-failing">1 of yours is failing</span>' + sdot + '<span class="c-changes">1 has changes requested</span>' + sdot + 'refreshed 2 min ago', '<span class="tx3">⏎ open in window  ·  O open on GitHub  ·  C checkout branch  ·  ⌘C copy link</span>')
  const caps = callout(1, '<b>Needs you first.</b> Review requests come before your own pull requests, then Drafts and old ones in the window.', 40, 130, 300)
    + callout(2, '<b>CI is its own column</b> instead of text in a description. A table has the room the VS Code tree did not.', 1120, 130, 290)
  return board(scene(900, `${menuBar({ badge: true })}${hwNotch()}${panel}${caps}${title('Open: Pull requests', 'PR Overview inside the notch: the four review states and the checks column', 460)}${specs(560, [
    ['Where the numbers come from', 'The same GraphQL search as PR Overview: <code>is:pr is:open author:@me</code> and <code>review-requested:@me</code>, five repositories per query, with reviewDecision, mergeable and statusCheckRollup.'],
    ['What is new in the app', 'Per check name, state and time (the rollup alone gives counts) for the inspector and the live activity. Merged pull requests: one that leaves the open list is looked up once, so a merge is told apart from a close.'],
    ['Order', 'Review requests first, then your own pull requests by last update. Drafts and anything older than a week are in the window, not in the notch.'],
  ])}`))
}

export const OPEN_CSS = `
.nt-tbl{padding:0 0}
.nt-ft{position:absolute;left:0;right:0;bottom:14px;height:24px;display:flex;align-items:center;gap:8px;padding:0 12px;font-size:11.5px;color:rgba(255,255,255,.7);border-top:1px solid rgba(255,255,255,.08)}
.cf{height:26px;display:flex;align-items:center;gap:7px;padding:0 6px;font-size:12.5px;white-space:nowrap;overflow:hidden}
.cf-s{width:15px;height:15px;border-radius:4px;font:700 9.5px/15px system-ui;text-align:center;flex:none}
.s-M{background:rgba(226,192,141,.2);color:#e2c08d}
.s-A{background:rgba(129,184,139,.2);color:#81b88b}
.s-D{background:rgba(226,115,107,.2);color:#e2736b}
.s-U{background:rgba(115,201,145,.2);color:#73c991}
.cf-h{height:24px;display:flex;align-items:center;gap:6px;padding:0 4px;font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:rgba(255,255,255,.55)}
.cf-h .ic{width:12px;height:12px}
.cf-h i{font-style:normal;font-size:10.5px;min-width:17px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:rgba(255,255,255,.14);color:#fff;padding:0 4px}
.cm-ta{border:1px solid rgba(255,255,255,.18);background:rgba(255,255,255,.06);border-radius:8px;padding:8px 10px;font-size:12.5px;min-height:74px}
.cm-ta small{display:block;margin-top:8px;color:rgba(255,255,255,.45);font-size:11px}
.cm-ck{width:13px;height:13px;border-radius:3px;border:1px solid rgba(255,255,255,.35);display:inline-block}
.pr-h{height:26px;display:flex;align-items:center;gap:6px;padding:0 8px;font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:rgba(255,255,255,.55)}
.pr-h .ic{width:12px;height:12px}
.pr-h i{font-style:normal;font-size:10.5px;min-width:17px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:rgba(255,255,255,.14);color:#fff;padding:0 4px}
.pr-h i.w{background:#e2a53a;color:#1a1200}
.pr-r{height:27px;display:flex;align-items:center;gap:8px;padding:0 10px;font-size:12.5px;white-space:nowrap}
.pr-r:hover{background:rgba(255,255,255,.06)}
.pr-i{width:16px;display:flex}
.pr-n{width:34px;font-size:11.5px}
.pr-t{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis}
.pr-rp{width:78px;font-size:11.5px}
.pr-c{width:82px;display:flex;align-items:center;gap:5px;font-size:11.5px}
.pr-c .ic{width:13px;height:13px}
`
