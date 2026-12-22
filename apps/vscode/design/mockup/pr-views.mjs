import { ic } from './icons.mjs'
import { btn } from './views.mjs'
import { secHeader, windowShell } from './chrome.mjs'
import { PRS, REPOS, STATE_SHORT, inSection, prByNumber } from './pr-data.mjs'
import { age, av, short, stIcon, ciIcon, modeSeg, navTop, statusLine, prRowSide, prGroup, inspector } from './pr-parts.mjs'

const CUR = prByNumber(421)
const STATUS = statusLine([['5 need you'], ['1 failing', 'k-failing'], ['1 changes requested', 's-changes']], 'updated 2 min ago')

// The editor tab, tab label included.
export const prShell = (inner, sub = 'Pull requests') => windowShell({
  title: 'Git Atlas — harbor-api', secOpen: false,
  tabs: [{ icon: 'file', label: 'rate-limiter.ts' }, { icon: 'atlas', label: 'Git Atlas', sub, on: true }],
  editor: inner, secondary: '',
})

// ---- 32: the side bar ----
export function prsSidebar() {
  const rows = (list, sel) => list.map((p) => prRowSide(p, p.n === sel)).join('')
  const head = `<div class="md">${modeSeg('prs')}</div>
<div class="ah"><button class="sel f">${ic('cloud')}<span>github.com · 4 repositories</span>${ic('chev-d')}</button>${btn('sync', 'Refresh')}${btn('filter', 'Filter pull requests', 'hl')}${btn('fold', 'Collapse all')}${btn('expand', 'Open in editor tab')}${btn('gear', 'Settings')}</div>`
  const list = prGroup('Waiting for my review', 3, rows(inSection('review')), 'warn') + prGroup('My pull requests', 3, rows(inSection('mine'), 421)) + prGroup('Drafts', 1, rows(inSection('drafts')))
  const grip = '<div class="grip" style="border-top:1px solid var(--bd);background:var(--bg)"><i></i></div>'
  return `<div class="sec">${secHeader()}<div class="at">${head}${STATUS}<div class="rows">${list}</div>${grip}${inspector(CUR, { wide: false }).replace('class="pr-sheet"', 'class="pr-sheet" style="border-top:0;padding-top:4px"')}</div></div>`
}

// ---- 33 and 38: the editor tab ----
const chipSel = (label, value) => `<button class="sel">${label}<b style="font-weight:600">${value}</b>${ic('chev-d')}</button>`
export const wideBar = `<div class="tools">${chipSel('Repository ', 'All')}${chipSel('Author ', 'Anyone')}${chipSel('State ', 'Open')}${chipSel('Checks ', 'Any')}<span style="flex:1"></span><span class="pr-search">${ic('search')}Filter by title or number</span><span class="pr-fresh">${ic('sync')}2 min ago</span>${btn('dots', 'More')}${btn('gear', 'Settings')}</div>`

const navItem = (icon, label, count, { on = false, hot = false, dim = false } = {}) => `<button class="nv pr-nv${on ? ' on' : ''}${dim ? ' dim' : ''}">${ic(icon)}<span class="t">${label}</span>${count === '' ? '' : `<span class="pr-cnt${hot ? ' hot' : ''}">${count}</span>`}</button>`
const sec = (title, tools = '') => `<div class="hdr">${ic('chev-d')}${title}<span class="sp"></span>${tools}</div>`
export const prNav = (on = 'need') => `<div class="nav">${navTop('prs')}
${sec('Pull requests')}${navItem('pr', 'Needs you', 5, { on: on === 'need', hot: true })}${navItem('user', 'Mine', 3)}${navItem('pr-draft', 'Drafts', 1)}${navItem('list', 'All open', 7)}
${sec('Inbox')}${navItem('inbox', 'Unread', 4, { on: on === 'inbox', hot: true })}${navItem('bell', 'All notifications', '')}
${sec('Repositories', btn('plus', 'Add repository'))}${REPOS.map(([r, n]) => navItem('branch', r, n, { dim: n === 0 })).join('')}
</div>`

const cols = [['', 'c-st'], ['#', 'c-n'], ['Title', 'c-t'], ['Repository', 'c-r'], ['Author', 'c-a'], ['Review', 'c-v'], ['Checks', 'c-c'], ['Updated', 'c-u']]
const th = `<div class="th pr-th">${cols.map(([t, c]) => `<span class="${c}">${t}${t === 'Updated' ? `<span class="pr-sort">${ic('sort')}</span>` : ''}</span>`).join('')}</div>`
const tr = (p, sel) => `<button class="pr-tr${sel ? ' is-on' : ''}"><span class="c-st">${stIcon(p.state)}</span><span class="c-n mono">${p.n}</span><span class="c-t"><b>${p.title}</b>${p.conflict ? '<span class="pr-n k-conflict">conflicts</span>' : ''}</span><span class="c-r">${p.repo}</span><span class="c-a">${av(p.who)}${short(p.who)}</span><span class="c-v s-${p.state}">${STATE_SHORT[p.state]}</span><span class="c-c k-${p.ci}">${ciIcon(p.ci)}${p.ci === 'none' ? 'none' : p.ciText.split(' ').slice(0, 3).join(' ')}</span><span class="c-u">${age(p.min)}</span></button>`
const gh = (title, n, warn) => `<div class="pr-gh${warn ? ' warn' : ''}">${ic('chev-d')}${title}<i>${n}</i></div>`
const wideStatus = statusLine([['5 need you'], ['1 of yours is failing', 'k-failing'], ['1 has changes requested', 's-changes'], ['7 open']], 'updated 2 min ago · github.com')

export function wideTable() {
  const rows = gh('Waiting for my review', 3, true) + inSection('review').map((p) => tr(p)).join('') + gh('My pull requests', 3) + inSection('mine').map((p) => tr(p, p.n === 421)).join('') + gh('Drafts', 1) + inSection('drafts').map((p) => tr(p)).join('')
  return `<div class="tbl">${wideStatus}${th}<div class="rows" style="overflow:hidden">${rows}</div></div>`
}

export const prWide = (overlay = '') => prShell(`<div class="at">${wideBar}<div class="body">${prNav()}${wideTable()}<div class="dpn" style="width:380px">${inspector(CUR)}</div></div>${overlay}</div>`)

// ---- 38: right-click on a row ----
const mi = (label, kbd = '', cls = '') => `<div class="mi ${cls}">${label}${kbd ? `<kbd>${kbd}</kbd>` : ''}</div>`
export const rowMenu = () => `<div class="menu" style="left:420px;top:278px;width:318px">
<div class="mh">Pull request <span class="mono" style="text-transform:none">#421</span></div>
${mi('Open conversation', '↵')}${mi('Open in GitHub Pull Requests')}${mi('Open on GitHub', '⌘↵')}
<div class="ms"></div>
${mi('Show in graph', '', 'hv')}${mi('Check out <b>feature/rate-limiter</b>')}${mi('Compare with <b>main</b>')}
<div class="ms"></div>
${mi('Copy link')}${mi('Copy reference', 'lumen-labs/harbor-api#421')}${mi('Copy branch name')}
<div class="ms"></div>
${mi('Only this repository')}${mi('Only this author')}
</div>`
export const prMenuBoard = () => prWide(rowMenu())
export const allOpen = PRS.length
