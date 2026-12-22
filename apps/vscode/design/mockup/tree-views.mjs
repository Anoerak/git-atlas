import { ic } from './icons.mjs'
import { btn, nav, wideTools, wideShell } from './views.mjs'
import { byId } from './facts.mjs'
import { ALL, PAL, badgeHtml, buildRows } from './tree-rows.mjs'
import { panelHtml } from './tree-panel.mjs'
import { branchCard, commitCard, focusTip, viewPopover } from './tree-cards.mjs'
import { commitMenu } from './tree-menus.mjs'
import { moveDialog, pickCleanDialog, pickConflictDialog, whereDialog } from './tree-dialogs.mjs'

const LOAD_MORE = 'Showing 24 of 1,284 commits · <button style="color:var(--acc)">Load 500 more</button>'
const TOP = 72 // first row inside .at: toolbar 44 + column titles 28
const NAV_W = 236
const rowY = (index) => TOP + index * 28

// The editor tab with the 0.4 toolbar (Tools and the new View options button), built from static rows.
export function board({ entries = ALL, o = {}, navHtml = nav(), panel, overlay = () => '', view = false, foot = LOAD_MORE }) {
  const { html, gw, ci } = buildRows(entries, o)
  const tools = wideTools.replace(btn('gear', 'Settings'), btn('dots', 'Tools') + btn('sliders', 'View options', view ? 'on' : '') + btn('gear', 'Settings'))
  const th = `<div class="th"><span style="width:${gw}px;flex:none;padding-left:10px">Graph</span><span style="flex:1">Description</span><span class="col-a">Author</span><span class="col-d">Date</span><span class="col-h">Commit</span></div>`
  const table = `<div class="tbl">${th}<div class="rows">${html}<div class="cr" style="justify-content:center;color:var(--mut);height:34px">${foot}</div></div></div>`
  return wideShell(`<div class="at">${tools}<div class="body">${navHtml}${table}${panel}</div>${overlay({ gw, ci })}</div>`)
}

// 15 (idea 1): hovering a commit
export const commitCardBoard = () => board({ o: { sel: 'r5', hover: 'mg' }, panel: panelHtml('r5'), overlay: ({ gw }) => commitCard('mg', NAV_W + gw + 60, rowY(4) + 32) })

// 16 (idea 2): hovering a branch in the list
export const branchCardBoard = () => board({
  o: { sel: 'r5' }, panel: panelHtml('r5'), navHtml: nav().replace('<button class="nv cur">', '<button class="nv cur hv">'),
  overlay: () => branchCard(NAV_W + 8, 62),
})

// 17 (idea 3): hovering a branch badge dims everything that is not on that branch
const OWN = new Set(['wip', 'r5', 'r4', 'rm', 'r3', 'r2', 'r1'])
export const focusBoard = () => board({
  o: { sel: 'r5', hover: 'r5', focus: OWN, focusEnd: 'r1' }, panel: panelHtml('r5'),
  overlay: ({ gw }) => focusTip(NAV_W + gw, rowY(1) + 30),
  foot: 'Focused on feature/rate-limiter · 6 of 24 commits at full strength · <button style="color:var(--acc)">Esc to clear</button>',
})

// 18 (idea 4): runs of plain commits collapsed, date separators, and the View options popover
const sep = (label, count) => ({ type: 'sep', label, count })
const commit = (id) => ({ type: 'commit', id })
const run = (id, ...ids) => ({ type: 'run', id, ids })
const SIMPLE = [
  sep('Today', '6 commits'), { type: 'wip' }, ...['r5', 'r4', 'b1', 'mg', 'rm', 'd3'].map(commit),
  sep('Yesterday', '5 commits'), commit('r3'), run('run1', 'd2', 'd1'), commit('mp'), commit('r2'),
  sep('Last 7 days', '7 commits'), ...['f2', 'r1', 'm2', 'f1', 'mh', 'h1', 'm1'].map(commit),
  sep('Earlier in December', '2 commits'), run('run2', 'c2', 'c1'),
  sep('November', '3 commits'), commit('c0'), run('run3', 'x1', 'x2'),
]
export const simplifyBoard = () => board({
  entries: SIMPLE, o: { sel: 'r5', hover: 'run1' }, panel: panelHtml('r5'), view: true, overlay: () => viewPopover(1062, 46),
  foot: 'Showing 24 commits in 21 rows · 3 runs collapsed · <button style="color:var(--acc)">Load 500 more</button>',
})

// 19 (ideas 5 to 8): the commit menu with its four new entries
export const menuBoard = () => board({ o: { sel: 'f2' }, panel: panelHtml('f2'), overlay: () => commitMenu('f2', 540, 60) })

// 20 to 22, 24: dialogs over the graph
export const whereBoard = () => board({ o: { sel: 'f2' }, panel: panelHtml('f2'), overlay: whereDialog })
export const pickConflictBoard = () => board({ o: { sel: 'f2' }, panel: panelHtml('f2'), overlay: pickConflictDialog })
export const pickCleanBoard = () => board({ o: { sel: 'b1' }, panel: panelHtml('b1'), overlay: pickCleanDialog })
export const moveBoard = () => board({ o: { sel: 'd3' }, panel: panelHtml('d3'), overlay: moveDialog })

// 23 (idea 7): dragging a branch badge onto a commit
export const dragBoard = () => board({
  o: { sel: 'd3', drop: 'mg', fade: 'feature/oauth-device-flow' }, panel: panelHtml('d3'),
  overlay: ({ gw, ci }) => {
    const x = NAV_W + gw + 190, y = rowY(4) + 8
    const ghost = badgeHtml(['local', 'feature/oauth-device-flow', true], PAL[ci.d3])
    return `<div class="ghost" style="left:${x}px;top:${y}px">${ghost}</div><div class="dragtip" style="left:${x + 14}px;top:${y + 34}px"><span>${ic('move')}Move <b>feature/oauth-device-flow</b> here</span><small>Fast-forward · adds 4 commits · drop to confirm</small></div>`
  },
})

// 25 (idea 8): a Pinned section in the list, a pin on the rows, a note in the detail panel
const PINS = [['f2', 'Backport to release/2.7'], ['mg', 'Check before the release'], ['r3', 'Look at the clock skew case']]
const pinnedNav = () => `<div class="hdr">${ic('chev-d')}Pinned<i>${PINS.length}</i><span class="sp"></span></div>${PINS.map(([id, note], i) => `<button class="nv pnv${i === 0 ? ' on' : ''}">${ic('pin')}<span class="t"><b>${byId[id].s}</b><small>${note}</small></span><span class="ab">${byId[id].sha}</span></button>`).join('')}`
export const pinnedBoard = () => board({
  o: { sel: 'f2', pinned: new Set(PINS.map(([id]) => id)) },
  navHtml: nav().replace('<div class="nav">', `<div class="nav">${pinnedNav()}`),
  panel: panelHtml('f2', { pin: 'Backport to release/2.7. Needs <span class="mono">ad58213</span> first.' }),
})
