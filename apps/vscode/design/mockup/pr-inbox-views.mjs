import { ic } from './icons.mjs'
import { btn } from './views.mjs'
import { secHeader } from './chrome.mjs'
import { INBOX, REPOS, prByNumber } from './pr-data.mjs'
import { age, modeSeg, navTop, statusLine, prGroup, inspector } from './pr-parts.mjs'
import { prShell, prNav } from './pr-views.mjs'

const dayOf = (m) => (m < 1440 ? 'Today' : m < 2880 ? 'Yesterday' : 'Earlier')
const kindIcon = (n) => {
  if (n.reason === 'Merged') return `<span class="in-k" style="color:#a371f7">${ic('merged')}</span>`
  const [icon, tone] = { pr: ['pr', n.n === 231 ? 's-waiting' : 's-open'], issue: ['issue', 'k-passing'], ci: ['fail', 'k-failing'], release: ['tag', 's-draft'] }[n.kind]
  return `<span class="in-k ${tone}">${ic(icon)}</span>`
}
// A button inside a button is invalid HTML, so the hover actions are spans with a role.
const act = (icon, label) => `<span class="ib" role="button" aria-label="${label}">${ic(icon)}</span>`
const ref = (n) => `${n.repo}${n.n ? ` #${n.n}` : ''}`
const days = (list) => ['Today', 'Yesterday', 'Earlier'].map((d) => [d, list.filter((n) => dayOf(n.min) === d)]).filter(([, g]) => g.length)

const DONE = `<button class="pb">${ic('comment')}Open conversation</button><button class="pb s">${ic('check')}Done</button><button class="pb s">${ic('mute')}Mute</button>${btn('ext', 'Open on GitHub')}`

// ---- 36: the side bar ----
const rowSide = (n, sel) => `<button class="in-row${n.unread ? '' : ' read'}${sel ? ' is-on' : ''}"><i class="in-dot${n.unread ? ' on' : ''}"></i>${kindIcon(n)}<span class="pr-b"><span class="pr-l1"><span class="pr-t">${n.title}</span>${sel ? `<span class="in-act">${act('check', 'Mark as done')}${act('mute', 'Mute thread')}</span>` : `<span class="pr-age">${age(n.min)}</span>`}</span><span class="pr-l2"><span class="mono">${ref(n)}</span><span>${n.reason}</span></span></span></button>`
export function inboxSidebar() {
  const seg = `<div class="seg"><button>Unread<i>4</i></button><button class="on">All</button><button>Participating</button></div>`
  const head = `<div class="md">${modeSeg('inbox')}</div><div class="ah">${seg}<span class="ah-sp"></span>${btn('filter', 'Filter by reason or repository')}${btn('list', 'Group by day', 'hl')}${btn('check', 'Mark all as done')}${btn('expand', 'Open in editor tab')}${btn('gear', 'Settings')}</div>`
  const sl = statusLine([['4 unread'], ['1 review request'], ['1 mention']], 'checked 40 s ago')
  const list = days(INBOX).map(([d, g]) => prGroup(d, g.length, g.map((n) => rowSide(n, n.id === 1)).join(''))).join('')
  const grip = '<div class="grip" style="border-top:1px solid var(--bd);background:var(--bg)"><i></i></div>'
  const sheet = inspector(prByNumber(231), { wide: false, actions: DONE }).replace('class="pr-sheet"', 'class="pr-sheet" style="border-top:0;padding-top:4px"')
  return `<div class="sec">${secHeader()}<div class="at">${head}${sl}<div class="rows">${list}</div>${grip}${sheet}</div></div>`
}

// ---- 37: the editor tab, after Done was clicked on "Rename the density tokens" ----
const chipSel = (label, value) => `<button class="sel">${label}<b style="font-weight:600">${value}</b>${ic('chev-d')}</button>`
const bar = `<div class="tools">${chipSel('Reason ', 'All')}${chipSel('Repository ', 'All')}${chipSel('Group by ', 'Day')}<span style="flex:1"></span><span class="pr-search">${ic('search')}Filter notifications</span><span class="pr-fresh">${ic('sync')}checked 40 s ago</span>${btn('dots', 'More')}${btn('gear', 'Settings')}</div>`
const navItem = (icon, label, count, { on = false, hot = false, dim = false } = {}) => `<button class="nv pr-nv${on ? ' on' : ''}${dim ? ' dim' : ''}">${ic(icon)}<span class="t">${label}</span><span class="pr-cnt${hot ? ' hot' : ''}">${count}</span></button>`
const hdr = (t) => `<div class="hdr">${ic('chev-d')}${t}</div>`
const nav = `<div class="nav">${navTop('inbox')}${hdr('Inbox')}${navItem('inbox', 'Unread', 4, { hot: true })}${navItem('bell', 'All notifications', 6, { on: true })}${navItem('user', 'Participating', 3)}
${hdr('Reason')}${[['Review requested', 1], ['Mentioned you', 1], ['Merged', 1], ['CI activity', 1], ['Assigned to you', 0], ['Subscribed', 2]].map(([r, n]) => navItem('filter', r, n, { dim: n === 0 })).join('')}
${hdr('Repositories')}${REPOS.map(([r]) => navItem('branch', r, INBOX.filter((n) => n.repo === r && n.id !== 5).length)).join('')}</div>`
const cols = [['', 'c-d'], ['', 'c-k'], ['Repository', 'c-r'], ['Title', 'c-t'], ['Reason', 'c-w'], ['Updated', 'c-u']]
const th = `<div class="th in-th">${cols.map(([t, c]) => `<span class="${c}">${t}</span>`).join('')}</div>`
const tr = (n, sel) => `<button class="in-tr${n.unread ? '' : ' read'}${sel ? ' is-on' : ''}"><span class="c-d"><i class="in-dot${n.unread ? ' on' : ''}" style="display:block"></i></span><span class="c-k">${kindIcon(n)}</span><span class="c-r">${n.repo}</span><span class="c-t">${n.title}</span><span class="c-w">${n.reason}</span><span class="c-u">${sel ? `<span class="in-act" style="display:inline-flex">${act('check', 'Mark as done')}${act('mute', 'Mute thread')}</span>` : age(n.min)}</span></button>`
const gh = (t, n) => `<div class="pr-gh">${ic('chev-d')}${t}<i>${n}</i></div>`
export function inboxWide() {
  const left = INBOX.filter((n) => n.id !== 5)
  const rows = days(left).map(([d, g]) => gh(d, g.length) + g.map((n) => tr(n, n.id === 1)).join('')).join('')
  const sl = statusLine([['4 unread'], ['1 review request'], ['1 mention'], ['6 in the inbox']], 'checked 40 s ago · github.com')
  const toast = `<div class="toast">${ic('check')}<span>Marked <b>Rename the density tokens</b> as done</span><button>Undo</button></div>`
  return prShell(`<div class="at">${bar}<div class="body">${nav}<div class="tbl">${sl}${th}<div class="rows" style="overflow:hidden">${rows}</div></div><div class="dpn" style="width:380px">${inspector(prByNumber(231), { actions: DONE })}</div></div>${toast}</div>`, 'Inbox')
}
