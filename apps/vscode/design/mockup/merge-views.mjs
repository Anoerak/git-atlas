import { ic } from './icons.mjs'
import { COMMITS } from './data.mjs'
import { secHeader } from './chrome.mjs'
import { atlasHead, btn, group, crow, cmpFile, sidebarCompare } from './views.mjs'

const byId = Object.fromEntries(COMMITS.map((c) => [c.id, c]))

const banner = (kind, title, text, extra = '') =>
  `<div class="mb ${kind}"><div class="mb-h">${ic(kind === 'ok' ? 'check' : 'warn')}${title}</div><div class="mb-t">${text}</div>${extra}</div>`

// Board 10: the existing Compare view plus a conflict banner and a C badge on the file.
export function compareConflict() {
  const file = `<div class="mb-f">${ic('file')}<span class="mono">openapi/harbor.yaml</span><span class="chip">both modified</span></div>`
  const note = banner('warn', 'Would conflict in 1 file', 'Merging <b>feature/rate-limiter</b> into <b>origin/main</b> changes the same lines as main. Checked with git merge-tree, nothing was changed.', file)
  let html = sidebarCompare().replace('<div class="rows" style="border-top', `<div style="padding-bottom:8px">${note}</div><div class="rows" style="border-top`)
  const start = html.indexOf('<button class="fi"><span class="st M">M</span><span class="fn">harbor.yaml</span>')
  const end = html.indexOf('</button>', start) + '</button>'.length
  const row = html.slice(start, end).replace('st M">M', 'st C">C')
  html = html.slice(0, start) + html.slice(end)
  const first = html.indexOf('<button class="fi">')
  return html.slice(0, first) + row + html.slice(first)
}

const pick = (label, value) => `<button class="sel"><span class="tx"><span class="l">${label}</span><span class="v">${value}</span></span>${ic('chev-d')}</button>`

// Board 11: the same banner when the merge is clean.
export function compareClean() {
  const files = [['M', 'src/pagination/cursor.ts', 18, 7], ['A', 'test/pagination/boundary.test.ts', 53, 0]]
  const ahead = ['f2', 'f1'].map((id) => crow(byId[id], '#4da3ff')).join('')
  const note = banner('ok', 'Merges cleanly', 'Merging <b>fix/pagination-offset</b> into <b>feature/oauth-device-flow</b> has no conflicts: 2 commits, 2 files. Checked with git merge-tree, nothing was changed.')
  return `<div class="sec">${secHeader()}<div class="at">${atlasHead('compare')}
<div class="cmp"><div class="pk">${pick('Base', 'feature/oauth-device-flow')}${btn('swap', 'Swap sides')}${pick('Compare', 'fix/pagination-offset')}</div>
<div class="seg" style="align-self:flex-start"><button>Tips</button><button class="on">Since merge base</button><button>Working tree</button></div>
<div class="sm"><div class="card"><b class="u">2</b><span>commits ahead</span></div><div class="card"><b class="dn">6</b><span>commits behind</span></div><div class="card"><b>2</b><span>files <span class="u">+71</span> <span class="dn">−7</span></span></div></div></div>
<div style="padding-bottom:8px">${note}</div>
<div class="rows" style="border-top:1px solid var(--bd)">
${group(true, 'Only on fix/pagination-offset', 2, btn('copy', 'Copy list'), ahead)}
${group(false, 'Only on feature/oauth-device-flow', 6, '', '')}
${group(true, 'Files changed', 2, btn('list', 'List view', 'hl') + btn('tree', 'Tree view'), files.map(cmpFile).join(''))}
</div></div></div>`
}

const radio = (on, title, hint) => `<div class="rd${on ? ' on' : ''}"><i></i><span>${title}<small>${hint}</small></span></div>`

// Board 9: confirmation dialog with the preview, drawn over the wide graph.
export function mergeDialog() {
  return `<div class="scrim" style="background: rgba(0,0,0,.55)"><div class="dlg">
<div class="dlg-h">${ic('merge')}Merge origin/main into feature/rate-limiter${btn('x', 'Close')}</div>
<div class="dlg-s">4 commits come in · 5 files change · <span style="color:var(--add)">+548</span> <span style="color:var(--del)">−2</span></div>
<div class="dlg-b">
<div class="pv">
<div class="pv-r">${ic('warn', 'ic w')}<b>1 file would conflict</b><small>checked just now</small></div>
<div class="pv-r">${ic('file')}<span class="mono">openapi/harbor.yaml</span><small>both modified</small></div>
<div class="pv-r">${ic('check', 'ic g')}<span>Your 6 uncommitted changes do not overlap with this merge</span></div>
<div class="pv-r">${ic('commit')}<span>4 commits come in</span><small class="mono">a71d35e e4c1f7a b6903de 0a97e6c</small></div>
</div>
${radio(true, 'Fast-forward when possible', 'Both branches have new commits, so a merge commit is created anyway.')}
${radio(false, 'Always create a merge commit', 'git merge --no-ff')}
</div>
<div class="dlg-f"><small>Nothing in your repository changes until you press Merge.</small><button class="pb s">Cancel</button><button class="pb">${ic('merge')}Merge, then resolve 1 conflict</button></div>
</div></div>`
}
