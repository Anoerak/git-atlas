import { PEOPLE, ago, absolute, fileObj } from './data.mjs'
import { ic } from './icons.mjs'
import { byId, branchesContaining, tagsContaining, exclusive } from './facts.mjs'
import { avatar } from './tree-rows.mjs'

const at = (x, y, w) => `left:${x}px;top:${y}px${w ? `;width:${w}px` : ''}`
export const refChip = (r) => `<span class="chip">${ic(r.kind === 'remote' ? 'cloud' : 'branch')}${r.name}${r.both ? ic('cloud') : ''}</span>`

// Hover card on a commit row (idea 1).
export function commitCard(id, x, y) {
  const c = byId[id], p = PEOPLE[c.who]
  const files = c.files.map(fileObj).sort((a, b) => b.add + b.del - (a.add + a.del))
  const add = files.reduce((s, f) => s + f.add, 0), del = files.reduce((s, f) => s + f.del, 0)
  const branches = branchesContaining(id), tags = tagsContaining(id)
  const shown = files.slice(0, 4)
  const lines = shown.map((f) => `<div class="hc-f"><span class="st ${f.st}">${f.st}</span><span class="fn">${f.name}</span><span class="fd">${f.dir}</span><span class="num"><span class="a">+${f.add}</span><span class="d">${f.del ? '−' + f.del : ''}</span></span></div>`).join('')
  const more = files.length > shown.length ? `<div class="hc-f" style="color:var(--dim)">and ${files.length - shown.length} more</div>` : ''
  const parents = c.p.map((q) => byId[q].sha).join(' · ')
  const tagLine = tags.length ? `<div class="hc-n">${ic('tag')}First in ${tags[0].name}</div>` : `<div class="hc-n">${ic('route')}Not in any tag yet</div>`
  return `<div class="hc" style="${at(x, y)}">
<div class="hc-h">${avatar(p)}<b>${p.name}</b><span>${ago(c.min)}</span><span class="r">${absolute(c.min)}</span></div>
<div class="hc-s">${c.s}</div>${c.body ? `<div class="hc-m">${c.body.split('\n')[0]}</div>` : ''}
<div class="hc-c"><span class="chip mono">${ic('commit')}${c.sha}</span><span class="chip">${c.p.length > 1 ? 'parents' : 'parent'} <span class="mono">${parents}</span></span></div>
<div class="hc-sec"><div class="hc-k">Files<span>${files.length} · <b class="a">+${add}</b> <b class="d">−${del}</b></span></div>${lines}${more}</div>
<div class="hc-sec"><div class="hc-k">Reachable from<span>${branches.length} ${branches.length === 1 ? 'branch' : 'branches'}</span></div><div class="chips">${branches.map(refChip).join('')}</div>${tagLine}</div>
<div class="hc-foot"><span><kbd>⌥</kbd>click to compare</span><span>Right-click for actions</span></div>
</div>`
}

// Last 14 days of commits that are only on the branch, oldest first; the day offset comes from the commit's age.
function activity(ids) {
  const days = Array.from({ length: 14 }, () => 0)
  ids.forEach((id) => { days[13 - Math.floor(byId[id].min / 1440)] += 1 })
  return `<div class="spk">${days.map((n) => `<i class="${n ? '' : 'z'}" style="height:${n ? 4 + n * 6 : 2}px"></i>`).join('')}</div>`
}

// Hover card on a branch in the list (idea 2). Numbers against main come from the same ancestry the graph uses.
export function branchCard(x, y) {
  const own = exclusive('r5', 'mg'), behind = exclusive('mg', 'r5')
  const tip = byId.r5
  return `<div class="hc" style="${at(x, y, 352)}">
<div class="hc-h">${ic('branch')}<b>feature/rate-limiter</b><span class="chip cur">current</span></div>
<div class="hc-m" style="padding-top:3px">Local branch · tracks origin/feature/rate-limiter</div>
<div class="hc-sec" style="margin-top:9px;padding:6px 0 7px">
<div class="kv"><span class="k">Last commit</span><span class="v">${tip.s}<small>${PEOPLE[tip.who].short} · ${ago(tip.min)} · ${tip.sha}</small></span></div>
<div class="kv"><span class="k">Started</span><span class="v">${ago(byId.r1.min)}, ${own.length} commits after it left main</span></div>
<div class="kv"><span class="k">Upstream</span><span class="v"><span class="u">↑2</span> ahead <span class="dn">↓0</span> behind · not pushed yet</span></div>
<div class="kv"><span class="k">Against main</span><span class="v"><span class="u">↑${own.length}</span> ahead <span class="dn">↓${behind.length}</span> behind origin/main</span></div>
<div class="kv"><span class="k">Merge check</span><span class="v"><span class="w">${ic('warn')}1 conflict in openapi/harbor.yaml</span><small>git merge-tree, nothing is changed</small></span></div>
<div class="kv"><span class="k">Local</span><span class="v">2 staged · 3 changed · 1 untracked · 1 stash</span></div>
<div class="kv"><span class="k">Activity</span><span class="v">${activity(own)}<small>${own.length} commits in the last 14 days</small></span></div>
</div>
<div class="hc-foot"><span>Click to show in the graph</span><span>Right-click for actions</span></div>
</div>`
}

const sw = (on) => `<span class="tsw${on ? ' on' : ''}"></span>`

// Popover of the new View options button (idea 4).
export function viewPopover(x, y) {
  return `<div class="pop" style="${at(x, y)}">
<div class="pop-h">View<span>saved for this workspace</span></div>
<div class="pop-r"><div class="l">First-parent only<small>Hide commits that were merged in from other branches</small></div>${sw(false)}</div>
<div class="pop-r"><div class="l">Collapse plain commits<small>Runs of <span class="stp"><i>−</i><b>2</b><i>+</i></span> or more with no branch, tag or merge</small></div>${sw(true)}</div>
<div class="pop-r"><div class="l">Date separators<small>Today, Yesterday, Last 7 days, then by month</small></div>${sw(true)}</div>
</div>`
}

// Tooltip that follows a hovered branch badge (idea 3).
export const focusTip = (x, y) => `<div class="tip2" style="${at(x, y)}">${ic('focus')}<b>Focus feature/rate-limiter</b><span>6 commits since main · click to keep</span></div>`
