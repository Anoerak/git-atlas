import { PEOPLE, agoShort, fileObj, WIP } from './data.mjs'
import { ic } from './icons.mjs'
import { windowShell } from './chrome.mjs'
import { btn, atlasHead, group } from './views.mjs'
import { secHeader } from './chrome.mjs'
import { byId } from './facts.mjs'
import { PAL, badgeHtml, avatar } from './tree-rows.mjs'
import { panelHtml } from './tree-panel.mjs'
import { board } from './tree-views.mjs'

const LANE = PAL[0]
const JOIN = PAL[2]
const BASE = 'mg'
const NEW_SUBJECT = 'Send Retry-After and X-RateLimit-Reset on 429 responses'
const SQUASHED_SUBJECT = 'Add rate-limit middleware with a Redis-backed token bucket'

const sums = (id) => {
  const files = byId[id].files.map(fileObj)
  return { n: files.length, add: files.reduce((a, f) => a + f.add, 0), del: files.reduce((a, f) => a + f.del, 0) }
}
const meta = (id) => {
  const s = sums(id)
  return `${s.n} files <span style="color:var(--add)">+${s.add}</span> <span style="color:var(--del)">−${s.del}</span>`
}

const ACTIONS = {
  pick: ['Pick', 'commit'], reword: ['Reword', 'pencil'], edit: ['Edit', 'file'],
  squash: ['Squash', 'merge'], fixup: ['Fixup', 'merge'], drop: ['Drop', 'trash'],
}

// The lane of one row: a line above and below the node, coloured when two commits are joined by a squash.
function lane({ first, last, joinUp, joinDown, node, ring }) {
  const up = first ? '' : `<path d="M22 0V27" stroke="${joinUp ? JOIN : LANE}" stroke-width="2" fill="none"/>`
  const down = last ? '' : `<path d="M22 27V54" stroke="${joinDown ? JOIN : LANE}" stroke-width="2" fill="none"/>`
  const col = ring ?? (joinUp || joinDown ? JOIN : LANE)
  const dot = node === 'ring' ? `<circle cx="22" cy="27" r="5" fill="var(--bg)" stroke="${col}" stroke-width="2"/>`
    : node === 'drop' ? `<circle cx="22" cy="27" r="5" fill="var(--bg)" stroke="var(--dim)" stroke-width="1.6" stroke-dasharray="2 2"/>`
    : `<circle cx="22" cy="27" r="5" fill="${col}"/>`
  return `<svg class="rb-ln" width="44" height="54" aria-hidden="true">${up}${down}${dot}</svg>`
}

const pill = (act, extra = '') => `<span class="rb-ac ${act === 'pick' ? '' : act} ${extra}">${ic(ACTIONS[act][1])}${ACTIONS[act][0]}${ic('chev-d')}</span>`

// One row of the plan. spec: id, act, sel, ph, status ('ok' | 'warn'), pushed, subject, line2, badges, lock, base
function rowHtml(spec, pos) {
  const c = byId[spec.id], p = PEOPLE[c.who]
  const act = spec.act ?? 'pick'
  const cls = ['rb-r', spec.sel && 'rbs', spec.ph && 'ph', act === 'drop' && 'drp', spec.lock && 'lk', spec.base && 'base'].filter(Boolean).join(' ')
  const ln = lane({ ...pos, node: spec.lock ? 'ring' : act === 'drop' ? 'drop' : spec.base ? 'ring' : 'fill', ring: spec.base ? PAL[1] : undefined })
  const grip = spec.lock || spec.base ? '' : ic('grip')
  const action = spec.base ? `<span class="rb-ac off">Onto</span>` : spec.lock ? `<span class="rb-ac off">${ic('lock')}Skipped</span>` : pill(act, spec.hv ? 'hv' : '')
  const subject = (spec.subject ?? c.s) + (spec.reworded ? ` <span style="color:var(--acc);display:inline-flex">${ic('pencil')}</span>` : '')
  const status = spec.status === 'ok' ? ic('check', 'ic g') : spec.status === 'warn' ? ic('warn', 'ic w') : ''
  const cloud = spec.pushed ? `<span title="Already on origin/feature/rate-limiter">${ic('cloud')}</span>` : ''
  return `<div class="${cls}"><span class="rb-gr">${grip}</span>${ln}${action}<span class="rb-tx"><span class="rb-sj">${(spec.badges ?? []).join('')}<span style="overflow:hidden;text-overflow:ellipsis">${subject}</span></span><small${spec.warn ? ' class="w"' : ''}>${spec.line2 ?? meta(spec.id)}</small></span><span class="rb-cl">${cloud}</span><span class="rb-st">${status}</span><span class="rb-au">${spec.lock || spec.base ? avatar(p).replace('<span', '<span style="opacity:.8"') : avatar(p)}<span>${p.short}</span></span><span class="rb-dt">${agoShort(c.min)}</span><span class="rb-hs">${c.sha}</span></div>`
}

// Newest first, like the graph. Specs are listed top to bottom and the lane joins are worked out from the actions.
function rows(specs) {
  return specs.map((s, i) => {
    const prev = specs[i - 1], joinDown = (s.act === 'squash' || s.act === 'fixup'), joinUp = prev && (prev.act === 'squash' || prev.act === 'fixup')
    return rowHtml(s, { first: i === 0, last: i === specs.length - 1, joinUp: !!joinUp, joinDown })
  }).join('')
}

const head = (id) => badgeHtml(['head', 'feature/rate-limiter'], LANE)
const origin = () => badgeHtml(['remote', 'origin/feature/rate-limiter'], LANE)
const mainBadge = () => badgeHtml(['local', 'main', true], PAL[1])

const SPEC_BASE = { id: BASE, base: true, badges: [mainBadge()], line2: 'The commits above are replayed on top of this one' }
const SPEC_MERGE = { id: 'rm', lock: true, line2: 'Not replayed: the branch is rebuilt on main, so this merge is not needed' }

function toolbar() {
  return `<div class="rb-t"><span class="rb-ti">${ic('rebase')}Interactive rebase</span><span class="chip cur">${ic('branch')}feature/rate-limiter</span><span class="rb-ar">${ic('chev-r')}</span><button class="sel" style="height:28px">onto ${ic('branch')}<b>main</b> <span class="mono" style="color:var(--mut)">a71d35e</span>${ic('chev-d')}</button><span class="rb-sp"></span><span class="rb-sw">Autosquash <i class="tsw"></i></span>${btn('undo', 'Reset the plan')}${btn('x', 'Close')}</div>`
}

const caption = `<div class="rb-cap">${ic('rebase')}Newest first. Git replays the commits from the bottom up, on top of <b style="color:var(--fg)">main</b><span class="sp"></span>${ic('cloud')}Already on origin/feature/rate-limiter: changing these needs a force push</div>`
const thead = `<div class="rb-th"><span style="width:66px"></span><span style="width:104px">Action</span><span style="flex:1;padding-left:12px">Commit</span><span style="width:26px"></span><span style="width:26px"></span><span style="width:116px">Author</span><span style="width:76px">Date</span><span style="width:68px">Hash</span></div>`

function bottom(summary, { reset = false, label = 'Rebase onto main' } = {}) {
  return `<div class="rb-b"><div class="rb-sum">${summary}</div>${reset ? `<button class="pb s">Reset plan</button>` : ''}<button class="pb">${ic('run')}${label}</button></div>`
}

const editorTab = (inner) => windowShell({
  title: 'Interactive rebase: feature/rate-limiter onto main — harbor-api', secOpen: false,
  tabs: [{ icon: 'file', label: 'rate-limiter.ts' }, { icon: 'atlas', label: 'Git Atlas', sub: 'harbor-api' }, { icon: 'rebase', label: 'Rebase feature/rate-limiter', on: true }],
  editor: inner, secondary: '',
})

function screen({ specs, panel, overlay = '', footer, listExtra = '' }) {
  return editorTab(`<div class="rb">${toolbar()}<div class="rb-body"><div class="rb-list">${caption}${thead}<div class="rb-rows">${rows(specs)}${listExtra}</div></div><div class="rb-p">${panel}</div></div>${footer}${overlay}</div>`)
}

// ---- 26: where it starts: the commit menu ----
const mi = (label, { kbd = '', cls = '', fresh = false, sub = false } = {}) => `<div class="mi ${cls}"><span>${label}</span>${fresh ? '<span class="nw">new</span>' : ''}${kbd ? `<kbd>${kbd}</kbd>` : ''}${sub ? ic('chev-r') : ''}</div>`
const ms = '<div class="ms"></div>'
const CUR = '<b>feature/rate-limiter</b>'
export function menuBoard() {
  const x = 540, y = 60
  const menu = `<div class="menu" style="left:${x}px;top:${y}px"><div class="mh">Commit <span class="mono" style="text-transform:none">a71d35e</span></div>
${mi('Checkout commit (detached)…')}${mi('Create branch here…', { kbd: 'B' })}${mi('Create tag here…', { kbd: 'T' })}
${ms}${mi(`Merge into ${CUR}…`)}${mi(`Rebase ${CUR} onto this…`)}${mi(`Interactive rebase ${CUR} onto this…`, { fresh: true, cls: 'hv' })}${mi('Cherry-pick…')}${mi('Revert…')}
${ms}${mi(`Reset ${CUR} to here`, { sub: true })}
${ms}${mi('Where did this go?…')}${mi('Cherry-pick onto branch', { sub: true })}${mi('Move branch here', { sub: true })}${mi('Pin commit', { kbd: 'P' })}
${ms}${mi('Compare with HEAD')}${mi('Compare with working tree')}${mi('Select for compare', { kbd: '⌥ click' })}
${ms}${mi('Copy commit hash', { kbd: '⌘C' })}${mi('Copy message')}${mi('Open on remote')}</div>`
  const tip = `<div class="tip2" style="left:${x + 322}px;top:${y + 160}px">${ic('rebase')}<b>4 commits</b><span>to replay onto main. Opens in an editor tab.</span></div>`
  return board({ o: { sel: 'mg' }, panel: panelHtml('mg'), overlay: () => menu + tip })
}

// ---- 27: the starting point, with the action picker open ----
const pk = (act, small, kbd, extra = '') => `<div class="rb-pk-i ${extra}">${ic(ACTIONS[act][1])}<span class="l"><b>${ACTIONS[act][0]}</b><small>${small}</small></span><kbd>${kbd}</kbd></div>`
export function startBoard() {
  const specs = [
    { id: 'r5', badges: [head()], status: 'warn', warn: true, line2: `${ic('warn')}Would conflict in openapi/harbor.yaml` },
    SPEC_MERGE,
    { id: 'r3', badges: [origin()], pushed: true, status: 'ok' },
    { id: 'r2', pushed: true, sel: true, hv: true, status: 'ok' },
    { id: 'r1', pushed: true, status: 'ok' },
    SPEC_BASE,
  ]
  const picker = `<div class="rb-pk" style="left:66px;top:304px"><div class="rb-pk-h">What happens to this commit</div>
${pk('pick', 'Keep the commit as it is', 'P', 'cur')}${pk('reword', 'Keep the changes, write a new message', 'R')}${pk('edit', 'Stop here so you can amend the commit', 'E')}${pk('squash', 'Meld into the commit below and combine both messages', 'S', 'on')}${pk('fixup', 'Meld into the commit below and keep its message', 'F')}<hr>${pk('drop', 'Remove the commit and its changes', 'D', 'dg')}</div>`
  const summary = `<b>4 commits</b><span class="tg">${ic('check')}No change to the plan yet</span><span class="tg w">${ic('warn')}Would stop at the last commit: openapi/harbor.yaml</span>`
  return screen({ specs, panel: panelHtml('r2'), overlay: picker, footer: bottom(summary, { label: 'Rebase onto main' }) })
}

// ---- 28: squash and reword, with the combined message ----
function squashPanel() {
  const s = { n: 5, add: 196, del: 1 }
  const rowsHtml = [['r1', 'Add rate-limit middleware skeleton'], ['r2', 'Add Redis-backed token bucket']].map(([id, subject]) => `<div class="rb-sr-r">${avatar(PEOPLE.mira)}<span class="sj">${subject}</span><small>${byId[id].sha}</small><button class="ib">Use this</button></div>`).join('')
  const files = [['A', 'src/rate-limit/limiter.ts', 54, 0], ['A', 'src/rate-limit/redis-store.ts', 88, 0], ['A', 'src/middleware/rate-limit.ts', 42, 0], ['M', 'src/config.ts', 9, 1], ['M', 'src/app.ts', 3, 0]]
  const fl = files.map(([st, path, a, d]) => {
    const cut = path.lastIndexOf('/')
    return `<div class="fi"><span class="st ${st}">${st}</span><span class="fn">${path.slice(cut + 1)}</span><span class="fd">${path.slice(0, cut + 1)}</span><span class="num"><span class="a">+${a}</span><span class="d">${d ? '−' + d : ''}</span></span></div>`
  }).join('')
  return `<div class="rb-ph"><span class="chip" style="color:#6fd8c2;border-color:color-mix(in srgb,${JOIN} 55%,transparent)">${ic('merge')}Squashed result</span><span class="sp" style="flex:1"></span><span style="font-size:11.5px;color:var(--mut)">2 commits become 1</span></div>
<div class="rb-lb">Subject</div><div class="rb-fl foc">${SQUASHED_SUBJECT}<span class="rb-cur"></span></div>
<div class="rb-lb">Description</div><div class="rb-fl tall">Optional. Git keeps both messages unless you write one here.</div>
<div class="rb-lb">Made from<span>Newest on top</span></div><div class="rb-sr">${rowsHtml}</div>
<div class="rb-lb">Files in the result<span>${s.n} files <b style="color:var(--add);font-weight:400">+${s.add}</b> <b style="color:var(--del);font-weight:400">−${s.del}</b></span></div><div style="margin-top:4px">${fl}</div>`
}
export function editBoard() {
  const specs = [
    { id: 'r5', act: 'reword', reworded: true, subject: NEW_SUBJECT, badges: [head()], status: 'warn', warn: true, line2: `${ic('warn')}Would conflict in openapi/harbor.yaml` },
    SPEC_MERGE,
    { id: 'r3', badges: [origin()], pushed: true, status: 'ok' },
    { id: 'r2', act: 'squash', pushed: true, sel: true, status: 'ok', line2: `${ic('merge')}Squashed into Add rate-limit middleware skeleton` },
    { id: 'r1', pushed: true, sel: true, status: 'ok', subject: SQUASHED_SUBJECT, reworded: true, line2: `Result of 2 commits · ${meta('r1').replace(/^\d+ files/, '5 files').replace('+54', '+196').replace('−0', '−1')}` },
    SPEC_BASE,
  ]
  const summary = `<b>4 commits become 3</b><span class="tg p">${ic('merge')}1 squashed</span><span class="tg b">${ic('pencil')}1 reworded</span><span class="tg w">${ic('warn')}Would stop at the last commit: openapi/harbor.yaml</span><span class="tg">${ic('cloud')}3 are already on origin</span>`
  return screen({ specs, panel: squashPanel(), footer: bottom(summary, { reset: true, label: 'Start rebase' }) })
}

// ---- 29: dragging a commit, with the conflict check ----
export function dragBoard() {
  const specs = [
    { id: 'r5', badges: [head()], status: 'ok' },
    SPEC_MERGE,
    { id: 'r3', badges: [origin()], pushed: true, ph: true },
    { id: 'r2', pushed: true, status: 'ok' },
    { id: 'r1', pushed: true, status: 'ok' },
    SPEC_BASE,
  ]
  const ROW = 54, DROP = 5 * ROW
  const ghost = `<div class="rb-gh" style="left:34px;top:${DROP + 10}px;width:872px">${rowHtml({ id: 'r3', badges: [origin()], pushed: true }, { first: true, last: true, joinUp: false, joinDown: false })}</div>`
  const line = `<div class="rb-dl" style="top:${DROP}px"></div>`
  const tip = `<div class="dragtip" style="left:150px;top:${DROP + ROW + 20}px;white-space:normal;width:520px"><span>${ic('move')}Move before <b>Add rate-limit middleware skeleton</b></span><small style="color:var(--mod)">Would conflict: src/rate-limit/limiter.ts is created by c4e2907, which would come after it</small></div>`
  const summary = `<b>4 commits</b><span class="tg">${ic('move')}Dragging Add sliding-window limiter</span><span class="tg">Checks run on a copy when you drop</span>`
  return screen({ specs, panel: panelHtml('r3'), listExtra: ghost + line + tip, footer: bottom(summary, { label: 'Rebase onto main' }) })
}

// ---- 30: confirm and start ----
const frame = (title, sub, body, foot) => `<div class="scrim" style="background:rgba(0,0,0,.55)"><div class="dlg md" style="width:720px"><div class="dlg-h">${ic('rebase')}${title}${btn('x', 'Close')}</div><div class="dlg-s">${sub}</div><div class="dlg-b">${body}</div><div class="dlg-f">${foot}</div></div></div>`
export function confirmBoard() {
  const r = (icon, cls, text, small = '') => `<div class="pv-r">${ic(icon, `ic ${cls}`)}<span>${text}</span>${small ? `<small>${small}</small>` : ''}</div>`
  const rowsHtml = [
    r('merge', 'g', `<b>Squash</b> <span class="mono">f05b48d</span> into <span class="mono">c4e2907</span>: ${SQUASHED_SUBJECT}`),
    r('pencil', 'g', `<b>Reword</b> <span class="mono">3f9a2c1</span>: ${NEW_SUBJECT}`),
    r('warn', 'w', `<b>Will stop at the last commit</b> on <span class="mono">openapi/harbor.yaml</span>`, 'changed on both sides'),
    r('cloud', 'w', `<b>3 commits are already on origin/feature/rate-limiter</b>`, 'their hashes change'),
  ].join('')
  const force = `<div class="rb-bn warn" style="margin:0"><div class="h">${ic('warn')}The branch needs a force push afterwards</div><p>Git Atlas pushes with <b>--force-with-lease</b>, which refuses if someone else pushed in the meantime. Force push is off in VS Code (<span class="mono">git.allowForcePush</span>).</p><div class="row2"><button class="pb s" style="height:26px">Turn on force push</button></div></div>`
  const ck = (on, text) => `<div class="ck"><i${on ? ' class="on"' : ''}>${on ? ic('check') : ''}</i>${text}</div>`
  const body = `<div class="pv">${rowsHtml}</div>${force}${ck(true, 'Stash my 5 uncommitted changes first and bring them back afterwards <span style="color:var(--dim)">(the untracked file stays where it is)</span>')}${ck(false, 'Keep a backup branch, <span class="mono">feature/rate-limiter-before-rebase</span>')}`
  const foot = `<small>Runs <span class="mono">git rebase -i</span>, so hooks and conflicts behave as in a terminal. Undo last action takes a finished rebase back.</small><button class="pb s">Cancel</button><button class="pb">${ic('run')}Start rebase</button>`
  const specs = [
    { id: 'r5', act: 'reword', reworded: true, subject: NEW_SUBJECT, badges: [head()], status: 'warn', warn: true, line2: `${ic('warn')}Would conflict in openapi/harbor.yaml` },
    SPEC_MERGE,
    { id: 'r3', badges: [origin()], pushed: true, status: 'ok' },
    { id: 'r2', act: 'squash', pushed: true, status: 'ok', line2: `${ic('merge')}Squashed into Add rate-limit middleware skeleton` },
    { id: 'r1', pushed: true, status: 'ok', subject: SQUASHED_SUBJECT, reworded: true, line2: 'Result of 2 commits · 5 files +196 −1' },
    SPEC_BASE,
  ]
  const overlay = frame('Rebase feature/rate-limiter onto main', '4 commits become 3 · replayed on top of a71d35e', body, foot)
  return screen({ specs, panel: squashPanel(), overlay, footer: bottom('<b>4 commits become 3</b>', { reset: true, label: 'Start rebase' }) })
}

// ---- 31: while the rebase is stopped (side bar, Changes tab) ----
const fileRow = ([st, path, add, del], extra = '') => {
  const cut = path.lastIndexOf('/')
  return `<div class="fi${extra}"><span class="st ${st}">${st}</span><span class="fn">${path.slice(cut + 1)}</span><span class="fd">${path.slice(0, cut + 1)}</span><span class="num"><span class="a">${add ? '+' + add : ''}</span><span class="d">${del ? '−' + del : ''}</span></span></div>`
}
export function progressSidebar() {
  const banner = `<div class="rbp"><div class="rbp-h">${ic('rebase')}Rebase in progress<small>feature/rate-limiter onto main</small></div>
<div class="rbp-bar"><i class="d"></i><i class="d"></i><i class="d"></i><i class="c"></i></div>
<div class="rbp-r"><span>Step <b>4 of 4</b>. Stopped at <span class="mono">3f9a2c1</span> <b>${NEW_SUBJECT}</b></span></div>
<div class="rbp-r"><span>1 file has conflicts. Resolve it, stage it, then continue. Your 5 stashed changes come back when the rebase ends.</span></div>
<div class="rbp-b"><button class="pb dim">${ic('run')}Continue</button><button class="pb s">${ic('skip')}Skip commit</button><button class="pb s dg">${ic('x')}Abort rebase</button></div></div>`
  const conflicts = fileRow(['C', 'openapi/harbor.yaml', 0, 0]).replace('<span class="num"><span class="a"></span><span class="d"></span></span>', `<span class="fd" style="margin-left:auto;flex:none;color:var(--del)">Both modified</span>`)
  const staged = [['M', 'src/middleware/rate-limit-headers.ts', 14, 3], ['M', 'src/rate-limit/limiter.ts', 6, 1], ['A', 'test/rate-limit/headers.test.ts', 58, 0], ['M', 'docs/api/rate-limits.md', 21, 4]].map((f) => fileRow(f)).join('')
  const head2 = atlasHead('changes').replace('<i>6</i>', '<i>5</i>')
  return `<div class="sec">${secHeader()}<div class="at">${head2}${banner}<div class="rows" style="border-top:1px solid var(--bd)">
${group(true, 'Merge conflicts', 1, btn('open', 'Open in merge editor'), conflicts)}
${group(true, 'Staged changes', 4, btn('x', 'Unstage all'), staged)}
</div></div></div>`
}
