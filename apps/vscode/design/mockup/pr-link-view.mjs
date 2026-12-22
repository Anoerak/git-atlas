import { ic } from './icons.mjs'
import { nav } from './views.mjs'
import { board } from './tree-views.mjs'
import { panelHtml } from './tree-panel.mjs'
import { navTop, stIcon } from './pr-parts.mjs'

const OWN = new Set(['wip', 'r5', 'r4', 'rm', 'r3', 'r2', 'r1'])
const chip = `<span class="prc">${ic('clock')}<b>#421</b>${ic('spinner')}</span>`
const block = `<div class="prb"><div class="prb-h">${stIcon('waiting')}<span><b>#421</b> Add sliding-window rate limiter with per-key quotas</span></div>
<div class="prb-m"><span class="k-running">checks running, 3 of 5</span><span class="k-conflict">conflicts with main</span><span style="color:var(--mut)">waiting for Priya N., Devon T.</span></div>
<div class="prb-a"><button class="sel">${ic('comment')}Open conversation</button><button class="sel">${ic('ext')}Open on GitHub</button></div></div>`

// 39: "Show in graph" from the pull request. The lane is focused, the branch carries its pull request, the panel names it.
export function graphLinkBoard() {
  const navHtml = nav().replace('<div class="nav">', `<div class="nav">${navTop('git')}`).replace('<span class="ab"><span class="u">↑2</span></span>', `${chip}<span class="ab"><span class="u">↑2</span></span>`)
  const html = board({
    o: { sel: 'r5', hover: 'r5', focus: OWN, focusEnd: 'r1' },
    panel: panelHtml('r5').replace('<div class="dpn">', `<div class="dpn">${block}`),
    navHtml,
    foot: 'Showing pull request #421 · feature/rate-limiter · 6 of 24 commits at full strength · <button style="color:var(--acc)">Esc to clear</button>',
  })
  return html.replace('<span>feature/rate-limiter</span></span>', `<span>feature/rate-limiter</span></span>${chip}`)
}
