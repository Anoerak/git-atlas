import { ic } from './icons.mjs'
import { PEOPLE } from './data.mjs'
import { CMP_FILES, btn, group } from './views.mjs'
import { CHECKS, checksOf, FILES } from './pr-data.mjs'

export const age = (m) => (m < 60 ? `${m}m` : m < 1440 ? `${Math.round(m / 60)}h` : `${Math.round(m / 1440)}d`)
export const av = (key, cls = '') => `<span class="av ${cls}" style="background:${PEOPLE[key].color}">${PEOPLE[key].ini}</span>`
export const short = (key) => PEOPLE[key].short

const STATE_ICON = { draft: 'pr-draft', waiting: 'clock', changes: 'changes', approved: 'approved', open: 'pr' }
const CI_ICON = { failing: 'fail', running: 'spinner', passing: 'ok', none: 'queued' }
const CHECK_ICON = { ok: 'ok', run: 'spinner', queued: 'queued', fail: 'fail' }
const CHECK_TONE = { ok: 'passing', run: 'running', queued: 'none', fail: 'failing' }
export const stIcon = (s) => `<span class="pr-st s-${s}">${ic(STATE_ICON[s])}</span>`
export const ciIcon = (c) => `<span class="pr-ci k-${c}">${ic(CI_ICON[c])}</span>`

// The page switch. Git keeps Graph, Changes and Compare; the two new tabs carry what needs you.
export function modeSeg(on, compact = false) {
  const tab = (id, icon, label, count) => `<button class="${on === id ? 'on' : ''}">${ic(icon)}${label}${count ? `<i>${count}</i>` : ''}</button>`
  return `<div class="seg pr-mode${compact ? ' cp' : ''}">${tab('git', 'graph', 'Git')}${tab('prs', 'pr', compact ? 'PRs' : 'Pull requests', 5)}${tab('inbox', 'inbox', 'Inbox', 4)}</div>`
}

// "5 need you · 1 failing ..." Each part is a button that jumps to the next matching row.
export const statusLine = (parts, tail) => `<div class="pr-sl">${parts.map(([text, tone]) => `<button class="${tone || ''}">${text}</button>`).join('<i>·</i>')}<span class="sp"></span><span>${tail}</span></div>`

const notes = (p) => [p.conflict ? '<span class="pr-n k-conflict">conflicts</span>' : '', p.ci === 'failing' ? '<span class="pr-n k-failing">checks failing</span>' : '', p.ci === 'running' ? '<span class="pr-n k-running">checks running</span>' : ''].join('')

// Two lines, like a graph row: state icon, title and CI on the first, repository, notes and age on the second.
export function prRowSide(p, sel = false) {
  const who = p.sec === 'review' ? `${av(p.who)}<span>${short(p.who)}</span>` : ''
  return `<button class="pr-row${sel ? ' is-on' : ''}">${stIcon(p.state)}<span class="pr-b"><span class="pr-l1"><span class="pr-t">${p.title}</span>${ciIcon(p.ci)}</span><span class="pr-l2">${who}<span class="mono">${p.repo} #${p.n}</span>${notes(p)}<span class="pr-age">${age(p.min)}</span></span></span></button>`
}

export const prGroup = (title, count, rows, tone = '') => group(true, title, count, '', rows).replace('<div class="hdr">', `<div class="hdr ${tone}">`)

export const checkChips = (checks = CHECKS) => `<div class="pr-cks">${checks.map((c) => `<span class="pr-cc k-${CHECK_TONE[c.st]}">${ic(CHECK_ICON[c.st])}<span>${c.name}</span></span>`).join('')}</div>`
export const checksList = (checks = CHECKS) => checks.map((c) => `<div class="pr-ck">${`<span class="k-${CHECK_TONE[c.st]}">${ic(CHECK_ICON[c.st])}</span>`}<span class="t">${c.name}</span><small class="mono">${c.time || 'queued'}</small></div>`).join('')

// Folders hold files; a folded folder shows its count and totals.
const dirOf = (path) => path.slice(0, path.lastIndexOf('/'))
export function fileTree(files = CMP_FILES, { fold = [], sel = '' } = {}) {
  const dirs = [...new Set(files.map((f) => dirOf(f[1])))].sort()
  return dirs.map((dir) => {
    const mine = files.filter((f) => dirOf(f[1]) === dir)
    const a = mine.reduce((s, f) => s + f[2], 0), d = mine.reduce((s, f) => s + f[3], 0)
    const open = !fold.includes(dir)
    const head = `<div class="fi dir pr-dir">${ic(open ? 'chev-d' : 'chev-r')}${ic('folder')}<span class="fn">${dir}</span>${open ? '' : `<span class="pr-fc">${mine.length} file${mine.length === 1 ? '' : 's'}</span><span class="num"><span class="a">+${a}</span><span class="d">${d ? '−' + d : ''}</span></span>`}</div>`
    if (!open) return head
    return head + mine.map(([st, path, fa, fd]) => `<button class="fi ind${sel === path ? ' on' : ''}"><span class="st ${st}">${st}</span><span class="fn">${path.slice(path.lastIndexOf('/') + 1)}</span><span class="num"><span class="a">+${fa}</span><span class="d">${fd ? '−' + fd : ''}</span></span></button>`).join('')
  }).join('')
}

const chip = (text) => `<span class="pr-chip mono">${text}</span>`
export const sumLine = (p) => `${p.files} files <b class="a">+${p.add}</b> <b class="d">−${p.del}</b>`

// The inspector: what the table row is about, with the actions.
export function inspector(p, { wide = true, actions = '' } = {}) {
  const sheet = wide ? 'pr-ins' : 'pr-sheet'
  return `<div class="${sheet}">
<div class="pr-ih">${stIcon(p.state)}<h3>${p.title}</h3></div>
<div class="pr-meta">lumen-labs/${p.repo} <span class="mono">#${p.n}</span> by ${short(p.who)}, opened ${p.min >= 60 ? Math.round(p.min / 60) + ' hours' : p.min + ' minutes'} ago</div>
<div class="pr-chips">${chip(p.branch)}<span class="pr-arrow">${ic('chev-r')}</span>${chip('main')}<span class="pr-sum">${sumLine(p)}</span></div>
<div class="pr-kv"><span>Review</span><span class="s-${p.state}">${p.review}</span></div>
${p.conflict ? `<div class="pr-kv"><span>Merge</span><span class="k-conflict">Conflicts with main in 1 file<br><small class="mono">openapi/harbor.yaml</small></span></div>` : ''}
<div class="pr-sec">Checks <span class="k-${p.ci}">${p.ciText}</span></div>
${wide ? checksList(checksOf(p)) : checkChips(checksOf(p))}
${wide ? `<div class="pr-sec">Files changed<span class="sp"></span>${btn('list', 'List view', 'hl')}${btn('tree', 'Tree view')}${btn('fold', 'Collapse all folders')}</div><div class="pr-files">${p.n === 421 ? fileTree(CMP_FILES, { fold: ['docs/api', 'openapi', 'test/rate-limit'] }) : fileTree(FILES[p.n] ?? [])}</div>` : ''}
<div class="pr-act">${actions || `<button class="pb">${ic('comment')}Open conversation</button><button class="pb s">${ic('graph')}Show in graph</button>${btn('ext', 'Open on GitHub')}${btn('dots', 'More')}`}</div>
</div>`
}

export const navTop = (on) => `<div class="pr-navtop">${modeSeg(on, true)}</div>`
