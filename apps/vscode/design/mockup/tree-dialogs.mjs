import { PEOPLE, ago } from './data.mjs'
import { ic } from './icons.mjs'
import { btn } from './views.mjs'
import { byId, REFS, branchesContaining, tagsContaining, exclusive, entryPoint } from './facts.mjs'
import { refChip } from './tree-cards.mjs'

const frame = (size, icon, title, sub, body, foot) =>
  `<div class="scrim" style="background:rgba(0,0,0,.55)"><div class="dlg ${size}"><div class="dlg-h">${ic(icon)}${title}${btn('x', 'Close')}</div><div class="dlg-s">${sub}</div><div class="dlg-b">${body}</div><div class="dlg-f">${foot}</div></div></div>`
const who = (id) => `${PEOPLE[byId[id].who].short} · ${ago(byId[id].min)}`
const step = (title, small, cls = '') => `<div class="tl-i ${cls}">${title}<small>${small}</small></div>`

// Idea 5: where a commit went, from git branch --contains, git tag --contains and the first-parent line of each branch.
export function whereDialog() {
  const id = 'f2', c = byId[id]
  const has = branchesContaining(id)
  const missing = REFS.filter((r) => (r.kind === 'local' || r.kind === 'remote' || r.kind === 'head') && !has.includes(r))
  const onMain = byId[entryPoint('mg', id)], onFeature = byId[entryPoint('r5', id)]
  const tag = byId.m2
  const stats = `<div class="stats"><div class="card"><b>${has.length}</b><span>branches contain it</span></div><div class="card"><b>${tagsContaining(id).length}</b><span>tags contain it</span></div><div class="card"><b>#412</b><span>pull request that merged it</span></div></div>`
  const line = `<div class="tl">${step(`<b>Written</b> on <span class="chip">${ic('branch')}fix/pagination-offset</span>`, `${c.sha} · ${who(id)}`)}
${step(`<b>Merged into main</b> by pull request #412`, `${onMain.sha} ${onMain.s} · ${who(onMain.id)}`)}
${step(`<b>Reached feature/rate-limiter</b> when main was merged in`, `${onFeature.sha} ${onFeature.s} · ${who(onFeature.id)}`)}
${step('<b>Not in a release yet</b>', `The latest tag, v2.8.0-rc.1, was cut ${ago(tag.min)}, before this was merged. The next release from main will include it.`, 'no')}</div>`
  const body = `${stats}<div><span class="lbl">Journey</span>${line}</div><div><span class="lbl">Branches that have it</span><div class="chips">${has.map(refChip).join('')}</div></div><div><span class="lbl">Branches that do not</span><div class="chips">${missing.map((r) => refChip(r).replace('class="chip"', 'class="chip off"')).join('')}</div></div>`
  const foot = `<small>Read only, worked out from your local history.</small><button class="pb s">Copy as text</button><button class="pb s">${ic('cherry')}Cherry-pick onto a branch…</button><button class="pb">Close</button>`
  return frame('md', 'route', `Where did ${c.sha} go?`, `${c.s} · ${who(id)}`, body, foot)
}

const target = (commit, branch) => `<div class="pk"><button class="sel tgt"><span class="tx"><span class="l">Commit</span><span class="v">${commit}</span></span></button>${ic('chev-r')}<button class="sel tgt"><span class="tx"><span class="l">Onto branch</span><span class="v">${branch}</span></span>${ic('chev-d')}</button></div>`
const pv = (rows) => `<div class="pv">${rows.map((r) => `<div class="pv-r">${r}</div>`).join('')}</div>`
const SAFE = 'Built on a copy: your working tree and the checked out branch are not touched.'

// Idea 6, the case that cannot be applied: the file the commit edits does not exist on the target.
export function pickConflictDialog() {
  const rows = [
    `${ic('warn', 'ic w')}<b>1 file would conflict</b><small>checked just now</small>`,
    `${ic('file', 'ic e')}<span class="mono">test/pagination/boundary.test.ts</span><small>edited here, missing on release/2.7</small>`,
    `${ic('check', 'ic g')}<span class="mono">src/pagination/cursor.ts</span><small>applies cleanly · <span style="color:var(--add)">+18</span> <span style="color:var(--del)">−7</span></small>`,
    `${ic('commit', 'ic m')}<span>The test file is created by <span class="mono">ad58213</span>, which release/2.7 does not have either</span>`,
  ]
  const body = `${target('8d3c5b2 Fix off-by-one when the cursor lands on a page boundary', 'release/2.7')}${pv(rows)}<div class="mb-t">Git Atlas does not leave a half-finished cherry-pick behind. To resolve the conflict, check out release/2.7 and cherry-pick there.</div>`
  const foot = `<small>${SAFE}</small><button class="pb s">Cancel</button><button class="pb s">Check out release/2.7…</button><button class="pb off">${ic('cherry')}Cherry-pick</button>`
  return frame('md', 'cherry', 'Cherry-pick 8d3c5b2 onto release/2.7', '2 files change · <span style="color:var(--add)">+30</span> <span style="color:var(--del)">−10</span>', body, foot)
}

const radio = (on, title, hint) => `<div class="rd${on ? ' on' : ''}"><i></i><span>${title}<small>${hint}</small></span></div>`

// Idea 6, the usual case: applies cleanly, the commit lands on the other branch without a checkout.
export function pickCleanDialog() {
  const rows = [
    `${ic('check', 'ic g')}<b>Applies cleanly</b><small>checked just now</small>`,
    `${ic('file', 'ic m')}<span class="mono">package-lock.json</span><small><span style="color:var(--add)">+212</span> <span style="color:var(--del)">−188</span></small>`,
    `${ic('file', 'ic m')}<span class="mono">package.json</span><small><span style="color:var(--add)">+4</span> <span style="color:var(--del)">−4</span></small>`,
    `${ic('commit', 'ic m')}<span>release/2.7 moves from <span class="mono">d7a4b65</span> to a new commit. origin/release/2.7 stays where it is.</span>`,
  ]
  const msg = `<div class="cm-msg"><b>Pin transitive dependencies flagged by npm audit</b><br><br>(cherry picked from commit c20a6f8)</div>`
  const body = `${target('c20a6f8 Pin transitive dependencies flagged by npm audit', 'release/2.7')}${pv(rows)}${radio(true, 'Add it to release/2.7 and stay on feature/rate-limiter', 'Nothing is checked out, so your uncommitted changes are not in the way.')}${radio(false, 'Check out release/2.7 afterwards', 'You will need to commit or stash your 6 uncommitted changes first.')}<div class="ck"><i class="on">${ic('check')}</i>Record the original hash in the message (git cherry-pick -x)</div>${msg}`
  const foot = `<small>${SAFE}</small><button class="pb s">Cancel</button><button class="pb">${ic('cherry')}Cherry-pick onto release/2.7</button>`
  return frame('md', 'cherry', 'Cherry-pick c20a6f8 onto release/2.7', '1 commit · 2 files · <span style="color:var(--add)">+216</span> <span style="color:var(--del)">−192</span>', body, foot)
}

// Idea 7: confirmation after dropping a branch badge on a commit.
export function moveDialog() {
  const added = exclusive('mg', 'd3').map((id) => `<div class="pv-r">${ic('commit', 'ic m')}<span class="sj" style="flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${byId[id].s}</span><small class="mono">${byId[id].sha}</small></div>`).join('')
  const rows = `<div class="pv-r">${ic('check', 'ic g')}<b>Fast-forward</b><small>the branch only moves ahead</small></div><div class="pv-r">${ic('check', 'ic g')}<span>Not checked out here, so your working tree is not touched</span></div><div class="pv-r">${ic('commit', 'ic m')}<span>origin/feature/oauth-device-flow stays at <span class="mono">e4c1f7a</span>, the branch will be 4 ahead of it</span></div>`
  const body = `<div class="pk"><button class="sel tgt"><span class="tx"><span class="l">Branch</span><span class="v">feature/oauth-device-flow</span></span></button><span class="mono" style="color:var(--mut);white-space:nowrap">e4c1f7a ${ic('chev-r')} a71d35e</span></div><div class="pv">${rows}</div><div><span class="lbl">4 commits are added to the branch</span><div class="pv">${added}</div></div>`
  const foot = `<small>The old position, e4c1f7a, stays in the branch reflog.</small><button class="pb s">Cancel</button><button class="pb">${ic('move')}Move branch</button>`
  return frame('md', 'move', 'Move feature/oauth-device-flow to a71d35e', 'Merge pull request #418 from lumen-labs/feature/oauth-device-flow', body, foot)
}
