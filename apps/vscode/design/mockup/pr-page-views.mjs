import { ic } from './icons.mjs'
import { btn, CMP_FILES } from './views.mjs'
import { COMMITS, PEOPLE, ago } from './data.mjs'
import { hl, DIFF } from './code.mjs'
import { prByNumber, CONVO } from './pr-data.mjs'
import { av, short, stIcon, checksList, fileTree } from './pr-parts.mjs'
import { prShell } from './pr-views.mjs'

const P = prByNumber(421)
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const chip = (t) => `<span class="pr-chip mono">${t}</span>`

// Breadcrumb toolbar: back to the list, then the actions of this page.
const bar = `<div class="tools"><button class="ib" aria-label="Back to the list" style="gap:6px;padding:0 9px"><span style="display:inline-flex;transform:rotate(180deg)">${ic('chev-r')}</span>Pull requests</button><span class="vr"></span><span class="mut" style="color:var(--mut);font-size:12.5px">lumen-labs/harbor-api <b class="mono" style="color:var(--fg);font-weight:500">#421</b></span><span style="flex:1"></span><button class="sel">${ic('graph')}Show in graph</button><button class="sel">${ic('branch')}Check out</button><button class="sel">${ic('ext')}Open on GitHub${ic('chev-d')}</button>${btn('sync', 'Refresh')}${btn('gear', 'Settings')}</div>`

const top = (tab) => `<div class="pp-top"><div class="pp-title">${stIcon('waiting')}<h1>${P.title}<span class="pp-num">#${P.n}</span></h1></div>
<div class="pp-sub"><span class="pp-pill">${ic('pr')}Open</span>${av('mira')}<span><b>Mira K.</b> wants to merge 6 commits into ${chip('main')} from ${chip(P.branch)}</span><span>· opened 2 hours ago</span></div></div>
<div class="pp-tabs"><button class="${tab === 'c' ? 'on' : ''}">${ic('comment')}Conversation</button><button class="${tab === 'f' ? 'on' : ''}">${ic('file')}Files changed<i>12</i></button><button>${ic('ok')}Checks<i>5</i></button></div>`

const strip = `<div class="pp-ss">
<div><span class="k-running">${ic('spinner')}</span><span><b>Checks running</b><small>3 of 5 running, 2 passed</small></span></div>
<div><span class="s-waiting">${ic('clock')}</span><span><b>Review required</b><small>Waiting for Priya N. and Devon T.</small></span></div>
<div><span class="k-conflict">${ic('warn')}</span><span><b>Conflicts with main</b><small class="mono">openapi/harbor.yaml</small></span><button class="pb s">${ic('merge')}Preview merge</button></div></div>`

const md = (rows) => {
  const html = rows.map(([k, a, on]) => {
    if (k === 'p') return `<p>${a}</p>`
    if (k === 'h') return `<h4>${a}</h4>`
    if (k === 'li') return `<ul><li>${a}</li></ul>`
    return `<div class="pp-ck"><i class="${on ? 'on' : ''}">${on ? ic('check') : ''}</i><span>${a}</span></div>`
  }).join('')
  return `<div class="pp-md">${html.replace(/<\/ul><ul>/g, '')}</div>`
}

const description = `<div class="pp-c">${av('mira')}<div class="pp-card"><div class="pp-ch"><b>Mira K.</b><span>commented 2 hours ago</span><span class="sp"></span><span class="pp-role">Author</span></div>${md(CONVO.body)}</div></div>`

const cs = ['r1', 'r2', 'r3', 'rm', 'r4', 'r5'].map((id) => COMMITS.find((c) => c.id === id))
const commitsEvent = `<div class="pp-ev">${ic('commit')}${av('mira')}<span><b>Mira K.</b> pushed 6 commits</span>${cs.slice(-3).map((c) => `<span class="mono">${c.sha}</span>`).join('')}<span>and 3 more · 2 hours ago</span></div>`
const comment = (who, min, text) => `<div class="pp-c">${av(who)}<div class="pp-card"><div class="pp-ch"><b>${short(who)}</b><span>commented ${ago(min)}</span></div><div class="pp-md" style="padding:8px 14px">${text}</div></div></div>`

const T = CONVO.thread
const threadBody = (withHunk) => `${withHunk ? `<div class="pp-hunk"><div class="hf"><b class="mono">${T.file}</b> · line ${T.line}</div>${T.hunk.map(([k, n, t]) => `<div class="dl ${k === 'add' ? 'add' : ''}"><span class="ln">${n}</span><span class="ln"></span><span class="cl">${hl(t)}</span></div>`).join('')}</div>` : ''}
${T.comments.map((c) => `<div class="pp-th-c">${av(c.who)}<div><b>${short(c.who)}</b><small>${ago(c.min)}</small><div>${esc(c.text)}</div></div></div>`).join('')}
<div class="pp-foot">${ic('ext')}Reply on GitHub<span class="sp" style="flex:1"></span><span class="pp-un">Unresolved</span></div>`
const thread = (withHunk) => `<div class="pp-card">${threadBody(withHunk)}</div>`
const review = `<div class="pp-ev">${ic('comment')}${av('priya')}<span><b>Priya N.</b> reviewed and left 1 comment · ${ago(70)}</span></div><div class="pp-c" style="margin-left:40px">${thread(true)}</div>`

const side = `<div class="pp-side">
<div><h5>Reviewers</h5>${CONVO.reviewers.map(([k, st]) => `<div class="pp-who">${av(k)}<span>${PEOPLE[k].name}</span><small class="s-waiting">${ic('clock')}${st}</small></div>`).join('')}</div>
<div><h5>Assignees</h5><div class="pp-who">${av('mira')}<span>${PEOPLE.mira.name}</span></div></div>
<div><h5>Labels</h5>${CONVO.labels.map(([t, c]) => `<span class="pp-lab" style="color:${c};border-color:${c}66;background:${c}1f">${t}</span>`).join('')}</div>
<div><h5>Checks<span class="k-running">3 of 5 running</span></h5>${checksList()}</div>
<div><h5>Changes</h5><div style="font-size:12.5px">12 files <b style="color:var(--add);font-weight:600">+723</b> <b style="color:var(--del);font-weight:600">−5</b> in 6 commits</div></div>
</div>`

// 34
export const conversationBoard = () => prShell(`<div class="at">${bar}<div class="body"><div class="pp">${top('c')}<div class="pp-scroll">${strip}${description}${commitsEvent}${comment('devon', 100, 'Can you rebase onto main? <code>openapi/harbor.yaml</code> conflicts after #418.')}${review}</div></div>${side}</div></div>`, 'Pull request #421')

// 35: the diff, with the thread under the line it hangs on
function diffWithThread() {
  const row = (cls, a, b, t) => `<div class="dl ${cls}"><span class="ln">${a ?? ''}</span><span class="ln">${b ?? ''}</span><span class="cl">${hl(t)}</span></div>`
  return DIFF.map(([ln, lt, rn, rt, kind]) => {
    const html = kind === 'ctx' ? row('', ln, rn, rt) : kind === 'add' ? row('add', '', rn, rt) : kind === 'del' ? row('del', ln, '', lt) : row('del', ln, '', lt) + row('add', '', rn, rt)
    return rn === T.line ? html + `<div class="pp-inl"><div class="pp-card">${threadBody(false)}</div></div>` : html
  }).join('\n')
}
const FILE = 'src/middleware/rate-limit-headers.ts'
const tree = fileTree(CMP_FILES, { sel: FILE }).replace('<span class="fn">rate-limit-headers.ts</span>', `<span class="fn">rate-limit-headers.ts</span><span class="pp-cm">${ic('comment')}1</span>`)
const filesPane = `<div class="ft"><div class="ft-h"><b>12 files</b><span style="color:var(--add)">+723</span><span style="color:var(--del)">−5</span><span class="sp"></span>${btn('list', 'List view')}${btn('tree', 'Tree view', 'hl')}${btn('fold', 'Collapse all folders')}</div><div style="overflow:hidden;padding-top:4px">${tree}</div></div>`
const diffPane = `<div class="dv"><div class="dh"><b>${FILE}</b><span style="flex:1"></span><span style="color:var(--add)">+46</span><div class="seg" style="margin-left:8px"><button class="on">Unified</button><button>Side by side</button></div>${btn('open', 'Open in editor')}</div><div class="df">${diffWithThread()}</div></div>`
export const filesBoard = () => prShell(`<div class="at">${bar}<div class="pp">${top('f')}<div class="body" style="flex:1">${filesPane}${diffPane}</div></div></div>`, 'Pull request #421')
