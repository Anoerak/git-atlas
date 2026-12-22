import { ic } from './icons.mjs'
import { COMMITS, PEOPLE } from './data.mjs'
import { btn } from './views.mjs'

const byId = Object.fromEntries(COMMITS.map((c) => [c.id, c]))
const walk = (id, stop, out = []) => {
  const c = byId[id]
  if (!c || stop.has(id) || out.includes(c)) return out
  out.push(c)
  c.p.forEach((p) => walk(p, stop, out))
  return out
}

// Pull requests between v2.8.0-rc.1 (m2) and main (mg): the merge commit names the PR, its second-parent side holds the commits.
function pullRequests() {
  const base = new Set(walk('m2', new Set()).map((c) => c.id))
  const merges = [byId.mg, byId.mp]
  return merges.map((m) => {
    const num = m.s.match(/#(\d+)/)[1]
    const branch = m.s.replace(/^.*from [^/]+\//, '')
    const title = m.body ? m.body.replace(/\.$/, '').split('\n')[0] : branch
    const side = m.id === 'mg' ? byId.d3 : byId.f2
    const commits = walk(side.id, base).filter((c) => c.p.length < 2)
    return { num, title, commits }
  })
}

const item = (c) => `<span class="md-d">-</span> ${c.s} <span class="md-m">(</span><span class="md-c">\`${c.sha}\`</span><span class="md-m">, ${PEOPLE[c.who].short})</span>`

function lines(prs) {
  const out = ['<span class="md-h">## v2.8.0-rc.1...main</span>', '']
  prs.forEach((pr, i) => {
    out.push(`<span class="md-h">### ${pr.title} (#${pr.num})</span>`, '', ...pr.commits.map(item))
    if (i < prs.length - 1) out.push('')
  })
  return out
}

const ck = (on, label) => `<div class="ck"><i${on ? ' class="on"' : ''}>${on ? ic('check') : ''}</i>${label}</div>`
const sel = (v) => `<button class="sel" style="width:100%">${ic('tag')}<span style="flex:1">${v}</span>${ic('chev-d')}</button>`

export function notesDialog() {
  const prs = pullRequests()
  const md = lines(prs)
  const n = prs.reduce((a, p) => a + p.commits.length, 0)
  const authors = new Set(prs.flatMap((p) => p.commits.map((c) => c.who))).size
  return `<div class="scrim" style="background: rgba(0,0,0,.55)"><div class="dlg wd">
<div class="dlg-h">${ic('file')}Release notes${btn('x', 'Close')}</div>
<div class="dlg-s">Opened from the tag v2.8.0-rc.1. Copy the result into your changelog or a GitHub release.</div>
<div class="rn"><div class="rn-o">
<div><span class="l">From</span>${sel('v2.8.0-rc.1')}</div>
<div><span class="l">To</span>${sel('main')}</div>
<div><span class="l">Group by</span><div class="seg"><button class="on">Pull request</button><button>Author</button><button>None</button></div></div>
<div><span class="l">Each line shows</span><div style="display:flex;flex-direction:column;gap:8px">${ck(true, 'Short hash')}${ck(true, 'Author name')}${ck(false, 'Commit body')}</div></div>
<div class="sr-meta" style="margin-top:auto">7 commits in the range.<br><b>${n} changes</b> in ${prs.length} pull requests by ${authors} authors. The 2 merge commits become headings.</div>
</div><div class="rn-m"><div class="rn-t"><div class="seg"><button class="on">Markdown</button><button>Preview</button></div><span style="flex:1"></span><span class="sr-meta">${md.length} lines</span></div>
<div class="rn-src">${md.map((l) => `<div class="md-l">${l || '&nbsp;'}</div>`).join('')}</div></div></div>
<div class="dlg-f"><small>Titles come from the pull request merge commits, so a branch name is used when the merge has no title.</small><button class="pb s">${ic('open')}Open in editor</button><button class="pb">${ic('copy')}Copy Markdown</button></div>
</div></div>`
}
