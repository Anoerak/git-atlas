import { ic } from './icons.mjs'
import { WIP, COMMITS, PEOPLE } from './data.mjs'
import { diffRows } from './code.mjs'
import { secHeader, windowShell } from './chrome.mjs'

export const btn = (icon, label, extra = '', inner = '') => `<button class="ib ${extra}" aria-label="${label}">${ic(icon)}${inner}</button>`

// ---- shared pieces with holes (interactive artboards) ----
const pathSlots = [0, 1, 2, 3, 4, 5].map((k) => `<path d="{{ r.d${k} }}" stroke="{{ r.c${k} }}" stroke-width="2" fill="none" stroke-linecap="round"></path>`).join('')
const graphSvg = `<svg class="g" width="{{ r.gw }}" height="{{ r.h }}" aria-hidden="true">${pathSlots}<path d="{{ r.d6 }}" stroke="{{ r.c6 }}" stroke-width="2" fill="none" stroke-dasharray="3 3"></path><circle cx="{{ r.cx }}" cy="{{ r.cy }}" r="{{ r.hr }}" fill="{{ r.hf }}"></circle><circle cx="{{ r.cx }}" cy="{{ r.cy }}" r="{{ r.nr }}" fill="{{ r.nf }}" stroke="{{ r.ns }}" stroke-width="2" stroke-dasharray="{{ r.nda }}"></circle></svg>`
const badges = (list) => `<sc-for list="{{ ${list} }}" as="b" hint-placeholder-count="1"><span class="bg {{ b.cls }}" style="color: {{ b.fg }}; background: {{ b.bg }}; border-color: {{ b.bd }}"><svg class="ic" aria-hidden="true"><use href="{{ b.href }}"></use></svg><span>{{ b.label }}</span><sc-if value="{{ b.both }}" hint-placeholder-val="{{ false }}"><svg class="ic" aria-hidden="true"><use href="#i-cloud"></use></svg></sc-if></span></sc-for>`
const avatar = `<sc-if value="{{ r.showAv }}" hint-placeholder-val="{{ true }}"><span class="av" style="background: {{ r.avc }}">{{ r.ini }}</span></sc-if>`
const fileRow = (indent = '') => `<button class="fi {{ f.cls }}${indent}" onClick="{{ f.pick }}"><span class="st {{ f.st }}">{{ f.st }}</span><span class="fn {{ f.dcls }}">{{ f.name }}</span><span class="fd">{{ f.dir }}</span><span class="num"><span class="a">+{{ f.add }}</span><span class="d">−{{ f.del }}</span></span></button>`

const sidebarRows = `<sc-for list="{{ rows }}" as="r" hint-placeholder-count="9"><button class="row {{ r.cls }}" onClick="{{ r.pick }}">${graphSvg}<span class="rt"><span class="rt1">${badges('r.badges')}<span class="sj {{ r.sjc }}">{{ r.s }}</span></span><span class="rt2">${avatar}<span>{{ r.who }}</span><span>{{ r.ago }}</span><span>{{ r.meta }}</span><span class="sha" style="margin-left:auto">{{ r.sha }}</span></span></span></button></sc-for>`

const sheet = `<div class="dt"><span class="grip"><i></i></span>
<div class="dt-b"><div class="dt-s">{{ cur.s }}</div><sc-if value="{{ cur.hasBody }}" hint-placeholder-val="{{ true }}"><div class="dt-m" style="white-space: pre-line">{{ cur.body }}</div></sc-if>
<div class="dt-a"><span class="av" style="background: {{ cur.avc }}">{{ cur.ini }}</span><b>{{ cur.who }}</b><span>{{ cur.ago }}</span><span class="chip mono">${ic('commit')}{{ cur.sha }}</span><span class="chip">parent <span class="mono">{{ cur.parent }}</span></span></div></div>
<div class="fh"><b>{{ cur.nfiles }} files</b><span class="num"><span class="a" style="color:var(--add)">+{{ cur.add }}</span><span class="d" style="color:var(--del)">−{{ cur.del }}</span></span><span class="sp"></span>${btn('list', 'List view', 'hl')}${btn('tree', 'Tree view')}${btn('compare', 'Compare with working tree')}</div>
<div class="fl"><sc-for list="{{ files }}" as="f" hint-placeholder-count="4">${fileRow()}</sc-for></div></div>`

// ---- header used by the three sidebar tabs ----
export function atlasHead(tab) {
  const seg = (id, label, count) => `<button class="${tab === id ? 'on' : ''}">${label}${count ? `<i>${count}</i>` : ''}</button>`
  return `<div class="ah"><button class="sel f">${ic('branch')}<span>${'harbor-api'}</span>${ic('chev-d')}</button>${btn('sync', 'Fetch all remotes')}${btn('down', 'Pull')}${btn('up', 'Push 2 commits', 'hl', '<b>2</b>')}${btn('expand', 'Open in editor tab')}${btn('gear', 'Settings')}</div>
<div class="sub" style="height:44px;border-bottom:0"><div class="seg">${seg('graph', 'Graph')}${seg('changes', 'Changes', 6)}${seg('compare', 'Compare')}</div><span style="flex:1"></span>${btn('search', 'Search commits')}${btn('filter', 'Filter branches')}</div>`
}

const graphFilters = `<div class="sub"><button class="sel">${ic('branch')}All branches${ic('chev-d')}</button><button class="sel" aria-pressed="true">${ic('cloud')}Remotes${ic('check')}</button><button class="sel" aria-pressed="true">${ic('tag')}Tags${ic('check')}</button><button class="sel" aria-pressed="true">${ic('stash')}${ic('check')}</button></div>`

export function sidebarGraph(menu = '') {
  return `<div class="sec">${secHeader()}<div class="at">${atlasHead('graph')}${graphFilters}<div class="rows">${sidebarRows}</div>${sheet}${menu}</div></div>`
}

// ---- working changes ----
const wipRow = ([st, path, add, del], hover = false) => {
  const cut = path.lastIndexOf('/')
  const actions = hover ? `${btn('open', 'Open file')}${btn('undo', 'Discard changes')}${btn('plus', 'Stage')}` : `<span class="num"><span class="a">${add ? '+' + add : ''}</span><span class="d">${del ? '−' + del : ''}</span></span>`
  return `<div class="fi${hover ? ' on' : ''}"><span class="st ${st}">${st}</span><span class="fn ${st === 'D' ? 'D' : ''}">${path.slice(cut + 1)}</span><span class="fd">${path.slice(0, cut + 1)}</span>${actions}</div>`
}
export const group = (open, title, count, tools, rows) => `<div class="hdr">${ic(open ? 'chev-d' : 'chev-r')}${title}<i>${count}</i><span class="sp"></span>${tools}</div>${rows}`

export function sidebarChanges() {
  const staged = WIP.staged.map((f) => wipRow(f)).join('')
  const changed = WIP.changed.map((f, i) => wipRow(f, i === 0)).join('')
  const untracked = WIP.untracked.map((f) => wipRow(f)).join('')
  return `<div class="sec">${secHeader()}<div class="at">${atlasHead('changes')}
<div class="cm"><div class="ta">Expose Retry-After and X-RateLimit-Reset on 429 responses<small>Committing to feature/rate-limiter · ⌘↵ to commit</small></div>
<div class="ck"><i></i>Amend previous commit (3f9a2c1)</div>
<div class="cmr"><button class="pb">${ic('check')}Commit 2 staged</button><button class="pb s">${ic('stash')}Stash${ic('chev-d')}</button></div></div>
<div class="rows" style="border-top:1px solid var(--bd)">
${group(true, 'Staged changes', 2, btn('x', 'Unstage all'), staged)}
${group(true, 'Changes', 3, btn('undo', 'Discard all') + btn('plus', 'Stage all'), changed)}
${group(true, 'Untracked', 1, btn('plus', 'Stage all'), untracked)}
${group(true, 'Stashes', 1, '', `<div class="fi"><span class="st">${ic('stash')}</span><span class="fn">stash@{0}</span><span class="fd">WIP on feature/rate-limiter: retry-after jitter</span>${btn('down', 'Apply stash')}${btn('x', 'Drop stash')}</div>`)}
</div></div></div>`
}

// ---- compare ----
const cDot = (c) => `<i class="cd" style="background:${c}"></i>`
export const crow = (c, color) => `<button class="cr">${cDot(color)}<span class="sj">${c.s}</span><small class="mono">${c.sha}</small></button>`
const byId = Object.fromEntries(COMMITS.map((c) => [c.id, c]))
export const CMP_FILES = [
  ['A', 'src/rate-limit/sliding-window.ts', 131, 0], ['A', 'test/rate-limit/sliding-window.test.ts', 118, 0], ['A', 'test/rate-limit/limiter.test.ts', 96, 0],
  ['A', 'src/rate-limit/limiter.ts', 96, 0], ['A', 'src/rate-limit/redis-store.ts', 88, 0], ['A', 'test/rate-limit/headers.test.ts', 58, 0],
  ['A', 'src/middleware/rate-limit-headers.ts', 46, 0], ['A', 'src/middleware/rate-limit.ts', 42, 0], ['M', 'docs/api/rate-limits.md', 21, 4],
  ['M', 'src/config.ts', 15, 1], ['M', 'openapi/harbor.yaml', 9, 0], ['M', 'src/app.ts', 3, 0],
]
const fbar = (a, d) => {
  const t = a + d || 1
  const na = Math.round((a / t) * 5)
  return `<span class="bar">${[0, 1, 2, 3, 4].map((i) => `<i class="${i < na ? 'a' : d ? 'd' : 'a'}"></i>`).join('')}</span>`
}
export const cmpFile = ([st, path, a, d]) => {
  const cut = path.lastIndexOf('/')
  return `<button class="fi"><span class="st ${st}">${st}</span><span class="fn">${path.slice(cut + 1)}</span><span class="fd">${path.slice(0, cut + 1)}</span><span class="num"><span class="a">+${a}</span><span class="d">${d ? '−' + d : ''}</span></span>${fbar(a, d)}</button>`
}

export function sidebarCompare() {
  const pal = ['#4da3ff', '#c586c0', '#4ec9b0']
  const ahead = ['r5', 'r4', 'rm', 'r3', 'r2', 'r1'].map((id) => crow(byId[id], pal[0])).join('')
  const behind = ['mg', 'd3', 'd2', 'd1'].map((id) => crow(byId[id], id === 'mg' ? pal[1] : pal[2])).join('')
  const add = CMP_FILES.reduce((s, f) => s + f[2], 0), del = CMP_FILES.reduce((s, f) => s + f[3], 0)
  return `<div class="sec">${secHeader()}<div class="at">${atlasHead('compare')}
<div class="cmp"><div class="pk"><button class="sel"><span class="tx"><span class="l">Base</span><span class="v">origin/main</span></span>${ic('chev-d')}</button>${btn('swap', 'Swap sides')}<button class="sel"><span class="tx"><span class="l">Compare</span><span class="v">feature/rate-limiter</span></span>${ic('chev-d')}</button></div>
<div class="seg" style="align-self:flex-start"><button>Tips</button><button class="on">Since merge base</button><button>Working tree</button></div>
<div class="sm"><div class="card"><b class="u">6</b><span>commits ahead</span></div><div class="card"><b class="dn">4</b><span>commits behind</span></div><div class="card"><b>${CMP_FILES.length}</b><span>files <span class="u">+${add}</span> <span class="dn">−${del}</span></span></div></div></div>
<div class="rows" style="border-top:1px solid var(--bd)">
${group(true, 'Only on feature/rate-limiter', 6, btn('copy', 'Copy list'), ahead)}
${group(true, 'Only on origin/main', 4, '', behind)}
${group(true, 'Files changed', CMP_FILES.length, btn('list', 'List view', 'hl') + btn('tree', 'Tree view'), CMP_FILES.map(cmpFile).join(''))}
</div></div></div>`
}

// ---- wide view: editor tab ----
const navItem = (icon, label, extra = '', cls = '') => `<button class="nv ${cls}">${ic(icon)}<span class="t">${label}</span>${extra}${ic('eye', 'ic eye')}</button>`
const ab = (u, d) => `<span class="ab">${u ? `<span class="u">↑${u}</span>` : ''}${d ? `<span class="dn">↓${d}</span>` : ''}</span>`

export function nav() {
  const sec = (title, n, open, tools = '') => `<div class="hdr">${ic(open ? 'chev-d' : 'chev-r')}${title}<i>${n}</i><span class="sp"></span>${tools}</div>`
  return `<div class="nav">
${sec('Branches', 5, true, btn('plus', 'New branch'))}
${navItem('branch', 'feature/rate-limiter', ab(2, 0), 'cur')}${navItem('branch', 'main')}${navItem('branch', 'release/2.7')}${navItem('branch', 'feature/oauth-device-flow')}${navItem('branch', 'fix/pagination-offset', '<span class="ab">merged</span>')}
${sec('Remotes', 1, true, btn('plus', 'Add remote'))}
<button class="nv" style="padding-left:10px">${ic('chev-d')}${ic('cloud')}<span class="t">origin</span></button>
${['main', 'release/2.7', 'feature/rate-limiter', 'feature/oauth-device-flow', 'chore/audit-fixes'].map((n) => navItem('branch', n, '', 'sub2')).join('')}
${sec('Tags', 3, true)}
${['v2.8.0-rc.1', 'v2.7.3', 'v2.7.2'].map((n) => navItem('tag', n)).join('')}
${sec('Stashes', 1, true)}
${navItem('stash', 'WIP: retry-after jitter', `<span class="ab">stash@{0}</span>`)}
</div>`
}

const wideRows = `<sc-for list="{{ rows }}" as="r" hint-placeholder-count="24"><button class="row {{ r.cls }}" onClick="{{ r.pick }}">${graphSvg}<span class="rt"><span class="rt1">${badges('r.badges')}<span class="sj {{ r.sjc }}">{{ r.s }}</span><span class="mt">{{ r.meta }}</span></span></span><span class="col-a">${avatar}<span class="sj">{{ r.who }}</span></span><span class="col-d">{{ r.ago }}</span><span class="col-h sha">{{ r.sha }}</span></button></sc-for>`

const widePanel = `<div class="dpn"><div class="dt"><div class="dt-b" style="padding-top:14px"><div style="display:flex;gap:6px;margin-bottom:8px">${badges('cur.badges')}</div><div class="dt-s" style="font-size:15px">{{ cur.s }}</div><sc-if value="{{ cur.hasBody }}" hint-placeholder-val="{{ true }}"><div class="dt-m" style="white-space: pre-line;-webkit-line-clamp:7">{{ cur.body }}</div></sc-if>
<div class="dt-a" style="margin-top:14px"><span class="av" style="background: {{ cur.avc }};width:24px;height:24px;font-size:10px;line-height:24px">{{ cur.ini }}</span><span><b>{{ cur.who }}</b><br>{{ cur.abs }} · {{ cur.ago }}</span></div>
<div class="dt-a"><span class="chip mono">${ic('commit')}{{ cur.sha }}</span>${btn('copy', 'Copy full hash')}<span class="chip">parent <span class="mono">{{ cur.parent }}</span></span></div></div></div>
<div class="fh"><b>{{ cur.nfiles }} files changed</b><span class="num"><span class="a" style="color:var(--add)">+{{ cur.add }}</span><span class="d" style="color:var(--del)">−{{ cur.del }}</span></span><span class="sp"></span>${btn('list', 'List view')}${btn('tree', 'Tree view', 'hl')}${btn('compare', 'Compare with working tree')}</div>
<div class="fl"><sc-for list="{{ groups }}" as="g" hint-placeholder-count="3"><span class="fi dir" style="height:24px;color:var(--mut);font-size:11.5px">${ic('folder')}{{ g.dir }}</span><sc-for list="{{ g.files }}" as="f" hint-placeholder-count="2">${fileRow(' in')}</sc-for></sc-for></div></div>`

export const wideTools = `<div class="tools"><button class="sel">${ic('branch')}harbor-api${ic('chev-d')}</button><button class="sel">${ic('filter')}All branches${ic('chev-d')}</button><span class="vr"></span><button class="sel" aria-pressed="true">${ic('cloud')}Remotes${ic('check')}</button><button class="sel" aria-pressed="true">${ic('tag')}Tags${ic('check')}</button><button class="sel" aria-pressed="true">${ic('stash')}Stashes${ic('check')}</button><span class="inp">${ic('search')}Search commits, authors, hashes<kbd>⌘F</kbd></span><span style="flex:1"></span><button class="ib">${ic('sync')}Fetch<span style="color:var(--dim)">2 min ago</span></button><button class="ib">${ic('down')}Pull</button><button class="ib hl">${ic('up')}Push <b>2</b></button><span class="vr"></span>${btn('compare', 'Compare refs')}${btn('gear', 'Settings')}</div>`

export function wideGraph(menu = '', navigator = nav(), panel = widePanel) {
  const table = `<div class="tbl"><div class="th"><span style="width:{{ gw }}px;flex:none;padding-left:10px">Graph</span><span style="flex:1">Description</span><span class="col-a">Author</span><span class="col-d">Date</span><span class="col-h">Commit</span></div><div class="rows">${wideRows}<div class="cr" style="justify-content:center;color:var(--mut);height:34px">Showing 24 of 1,284 commits ${'·'} <button style="color:var(--acc)">Load 500 more</button></div></div></div>`
  return `<div class="at">${wideTools}<div class="body">${navigator}${table}${panel}</div>${menu}</div>`
}

export function contextMenu() {
  const it = (label, kbd = '', cls = '') => `<div class="mi ${cls}">${label}${kbd ? `<kbd>${kbd}</kbd>` : ''}</div>`
  const sub = (label, cls = '') => `<div class="mi ${cls}">${label}${ic('chev-r')}</div>`
  return `<div class="menu" style="left:600px;top:280px">
<div class="mh">Commit <span class="mono" style="text-transform:none">a71d35e</span></div>
${it('Checkout commit (detached)…')}${it('Create branch here…', 'B')}${it('Create tag here…', 'T')}
<div class="ms"></div>
${it('Merge into <b>feature/rate-limiter</b>…', '', 'hv')}${it('Rebase <b>feature/rate-limiter</b> onto this…')}${it('Cherry-pick…')}${it('Revert…')}
<div class="ms"></div>
${sub('Reset <b>feature/rate-limiter</b> to here')}
<div class="ms"></div>
${it('Compare with HEAD')}${it('Compare with working tree')}${it('Select for compare', '⌥ click')}
<div class="ms"></div>
${it('Copy commit hash', '⌘C')}${it('Copy message')}${it('Open on GitHub')}
</div>
<div class="menu" style="left:898px;top:506px;width:236px">${it('Soft: keep changes staged')}${it('Mixed: keep changes unstaged')}${it('Hard: discard all changes', '', 'dg')}</div>`
}

// ---- editor areas ----
export function diffEditor() {
  return `<div class="crumb">src ${ic('chev-r')} middleware ${ic('chev-r')} rate-limit-headers.ts</div><div class="df"><div class="dh"><b>rate-limit-headers.ts</b> 9be7d04 ↔ 3f9a2c1 <span style="flex:1"></span><span style="color:var(--add)">+14</span><span style="color:var(--del)">−3</span></div>
${diffRows()}</div>`
}

export const mainShell = (theme, secondary) => windowShell({
  title: 'rate-limit-headers.ts (9be7d04 ↔ 3f9a2c1) — harbor-api', secOpen: true,
  tabs: [{ icon: 'file', label: 'rate-limiter.ts' }, { icon: 'compare', label: 'rate-limit-headers.ts', sub: '9be7d04 ↔ 3f9a2c1', on: true }, { icon: 'file', label: 'redis-store.ts' }],
  editor: diffEditor(), secondary,
})

export const wideShell = (inner) => windowShell({
  title: 'Git Atlas — harbor-api', secOpen: false,
  tabs: [{ icon: 'file', label: 'rate-limiter.ts' }, { icon: 'atlas', label: 'Git Atlas', sub: 'harbor-api', on: true }],
  editor: inner, secondary: '',
})
