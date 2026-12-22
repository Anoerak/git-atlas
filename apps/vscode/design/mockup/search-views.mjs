import { ic } from './icons.mjs'
import { COMMITS, PEOPLE, ago, agoShort, absolute, fileObj } from './data.mjs'
import { secHeader } from './chrome.mjs'
import { atlasHead, btn, nav } from './views.mjs'

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const rx = (s) => s.replace(/[.*+?^$()|[\]\\]/g, '\\$&')
const mark = (text, q) => esc(text).replace(new RegExp('(' + rx(esc(q)) + ')', 'gi'), '<mark>$1</mark>')
const avatar = (who) => `<span class="av" style="background:${PEOPLE[who].color}">${PEOPLE[who].ini}</span>`
const byId = Object.fromEntries(COMMITS.map((c) => [c.id, c]))
const refBadge = (r) => `<span class="bg" style="color:#4da3ff;background:#4da3ff1a;border-color:#4da3ff73">${ic(r[0] === 'remote' ? 'cloud' : 'branch')}<span>${r[1]}</span></span>`

// Commits that are not in the loaded part of the graph (invented, older than the 24 shown).
const OLDER = [
  { sha: '4c7d0e2', who: 'tomas', min: 302400, s: 'Replace express-rate-limit with our own limiter interface' },
  { sha: 'b9e61a8', who: 'priya', min: 518400, s: 'Add per-IP limiter for the login endpoint' },
]

function line2(c, extra = '') {
  return `<span class="sr-l2"><span class="mono">${c.sha}</span><span>${PEOPLE[c.who].short}</span><span>${ago(c.min)}</span>${extra}</span>`
}

function messageRow(c, q, sel) {
  const body = c.body && !c.s.toLowerCase().includes(q) && c.body.toLowerCase().includes(q)
  const snippet = body ? c.body.split(/[.;]\s*/).find((p) => p.toLowerCase().includes(q)) : ''
  const refs = c.refs.filter((r) => r[0] === 'head' || r[0] === 'local' || r[0] === 'remote').slice(0, 1).map(refBadge).join('')
  return `<button class="sr-row${sel ? ' is-on' : ''}">${avatar(c.who)}<span class="sr-body"><span class="sr-sub">${mark(c.s, q)}</span>${snippet ? `<span class="sr-snip">…${mark(snippet, q)}…</span>` : ''}${line2(c, refs)}</span></button>`
}

const olderRow = (o, q) => `<button class="sr-row">${avatar(o.who)}<span class="sr-body"><span class="sr-sub">${mark(o.s, q)}</span>${line2(o, `<span class="sr-go">${ic('down')}Load graph to here</span>`)}</span></button>`

// Static copy of the detail sheet for one commit.
export function sheet(c, { wide = false, flag = '', height = 0 } = {}) {
  const files = c.files.map(fileObj)
  const add = files.reduce((a, f) => a + f.add, 0), del = files.reduce((a, f) => a + f.del, 0)
  const rows = files.map((f) => `<button class="fi${f.name === flag ? ' on' : ''}"><span class="st ${f.st}">${f.st}</span><span class="fn">${f.name}</span><span class="fd">${f.dir}</span>${f.name === flag ? '<span class="chip">match</span>' : ''}<span class="num"><span class="a">+${f.add}</span><span class="d">${f.del ? '−' + f.del : ''}</span></span></button>`).join('')
  const head = `<div class="dt"${height ? ` style="height:${height}px"` : ''}>${wide ? '' : '<span class="grip"><i></i></span>'}<div class="dt-b"${wide ? ' style="padding-top:14px"' : ''}><div class="dt-s">${esc(c.s)}</div>${c.body ? `<div class="dt-m" style="white-space:pre-line">${esc(c.body)}</div>` : ''}<div class="dt-a">${avatar(c.who)}<b>${PEOPLE[c.who].name}</b><span>${wide ? absolute(c.min) : ago(c.min)}</span><span class="chip mono">${ic('commit')}${c.sha}</span></div></div><div class="fh"><b>${files.length} files</b><span class="num"><span class="a" style="color:var(--add)">+${add}</span><span class="d" style="color:var(--del)">−${del}</span></span></div><div class="fl">${rows}</div></div>`
  return head
}

const tg = (label, on) => `<span class="sr-tg${on ? ' on' : ''}">${label}</span>`
const MODES = ['Message', 'Author', 'Hash', 'Content', 'File']
const modes = (on) => `<div class="sr-modes">${MODES.map((m) => `<span class="sr-mode${m === on ? ' on' : ''}">${m}</span>`).join('')}</div>`

export function searchSidebar() {
  const q = 'limiter'
  const hits = COMMITS.filter((c) => (c.s + ' ' + c.body).toLowerCase().includes(q))
  const total = hits.length + OLDER.length
  const head = atlasHead('graph').replace('aria-label="Search commits"', 'aria-label="Search commits" style="background:var(--hov);color:var(--fg)"')
  return `<div class="sec">${secHeader()}<div class="at">${head}
<div class="sr"><div class="sr-box">${ic('search')}<span class="sr-txt">${q}<i class="sr-caret"></i></span>${tg('Aa', false)}${tg('.*', false)}<span class="sr-count">${total}</span>${btn('x', 'Clear search')}</div>${modes('Message')}
<div class="sr-meta"><b>${total} commits</b> in the whole history of all branches, not only the 24 loaded in the graph.</div></div>
<div class="rows" style="border-top:1px solid var(--bd)">${hits.map((c, i) => messageRow(c, q, i === 0)).join('')}<div class="sr-div">Older than the loaded graph</div>${OLDER.map((o) => olderRow(o, q)).join('')}</div>
${sheet(byId.r5, { height: 232 })}</div></div>`
}

const WIDE_HITS = [
  { c: byId.r5, file: 'src/middleware/rate-limit-headers.ts', code: `+  res.setHeader('<mark>Retry-After</mark>', String(Math.ceil(result.resetMs / 1000)))` },
  { c: byId.x1, file: 'docs/webhooks.md', code: '+Receivers should honour the <mark>Retry-After</mark> header when we retry a delivery.' },
]
const WIDE_OLD = { sha: '71a3c9d', who: 'devon', min: 388800, s: 'Send Retry-After on the 503 maintenance page', file: 'src/routes/maintenance.ts', code: "+    res.set('<mark>Retry-After</mark>', '120')" }

const hitRow = (h, sel) => `<button class="row${sel ? ' is-on' : ''}" style="padding-left:14px"><span class="rt" style="padding-left:0"><span class="rt1"><span class="sj">${esc(h.c.s)}</span></span><span class="rt2"><span class="mono" style="color:var(--dim)">${h.file}</span></span><span class="sr-code">${h.code}</span></span><span class="col-a">${avatar(h.c.who)}<span class="sj">${PEOPLE[h.c.who].short}</span></span><span class="col-d">${agoShort(h.c.min)}</span><span class="col-h sha">${h.c.sha}</span></button>`

export function searchWide() {
  const tools = `<div class="tools"><button class="sel">${ic('branch')}harbor-api${ic('chev-d')}</button><span class="vr"></span><div class="sr-box" style="width:560px"><span class="sr-mode on" style="height:22px">Content${ic('chev-d')}</span><span class="sr-txt">Retry-After<i class="sr-caret"></i></span>${tg('Aa', false)}${tg('.*', false)}<span class="sr-count">3</span>${btn('x', 'Clear search')}</div><span style="flex:1"></span>${btn('compare', 'Compare refs')}${btn('gear', 'Settings')}</div>`
  const filters = `<div class="sub"><span style="font-size:11.5px;color:var(--dim)">Filters</span><button class="sel">${ic('user')}Author${ic('chev-d')}</button><button class="sel on">${ic('open')}Last 12 months${ic('chev-d')}</button><button class="sel">${ic('folder')}Any path${ic('chev-d')}</button><button class="sel">${ic('branch')}All branches${ic('chev-d')}</button><span style="flex:1"></span><span class="sr-meta">Content finds commits that <b>added or removed</b> this text (git log -S).</span></div>`
  const old = WIDE_OLD
  const oldRow = hitRow({ c: { s: old.s, who: old.who, min: old.min, sha: old.sha }, file: old.file, code: old.code }, false)
  const table = `<div class="tbl tbl-sr"><div class="th"><span style="flex:1;padding-left:14px">Description and matching line</span><span class="col-a">Author</span><span class="col-d">Date</span><span class="col-h">Commit</span></div><div class="rows">${WIDE_HITS.map((h, i) => hitRow(h, i === 0)).join('')}<div class="sr-div">Older than the loaded graph</div>${oldRow}</div><div class="sr-foot">3 commits in 1,284. Click a result to load the graph down to it and select it.</div></div>`
  const panel = `<div class="dpn">${sheet(byId.r5, { wide: true, flag: 'rate-limit-headers.ts' })}</div>`
  return `<div class="at">${tools}${filters}<div class="body">${nav()}${table}${panel}</div></div>`
}
