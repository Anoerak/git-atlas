import { COMMITS, PEOPLE, agoShort } from './data.mjs'
import { layoutGraph } from './layout.mjs'
import { THEMES } from './theme.mjs'
import { ic } from './icons.mjs'

const LANES = THEMES.dark.lanes
const WIP = { id: 'wip', p: ['r5'], wip: true }

// Static SVG for one row: lane segments grouped by colour, a dashed lane for the working changes, one node.
function rowSvg(row, g, H) {
  const by = new Map()
  for (const s of row.segs) {
    const key = s.dashed ? 'dash' : String(s.ci)
    by.set(key, (by.get(key) ?? '') + s.d)
  }
  const paths = [...by].map(([key, d]) => {
    const dash = key === 'dash'
    return `<path d="${d}" stroke="${dash ? 'rgba(255,255,255,.35)' : LANES[+key]}" stroke-width="2" fill="none" stroke-linecap="round"${dash ? ' stroke-dasharray="3 3"' : ''}/>`
  })
  const cx = g.X(row.col)
  const color = row.wip ? 'rgba(255,255,255,.5)' : LANES[row.ci]
  const node = row.wip
    ? `<circle cx="${cx}" cy="${H / 2}" r="4.2" fill="#000" stroke="${color}" stroke-width="2" stroke-dasharray="2.4 2"/>`
    : row.merge
      ? `<circle cx="${cx}" cy="${H / 2}" r="4.6" fill="#000" stroke="${color}" stroke-width="2.2"/>`
      : `<circle cx="${cx}" cy="${H / 2}" r="4.2" fill="${color}"/>`
  return `<svg width="${g.width}" height="${H}" aria-hidden="true" style="flex:none">${paths.join('')}${node}</svg>`
}

const badge = ([kind, name, both], color) => {
  if (kind === 'head') return `<span class="bgx2" style="background:#0a84ff;border-color:#0a84ff;color:#fff">${ic('branch')}${name}</span>`
  if (kind === 'tag') return `<span class="bgx2" style="color:#e2c08d;border-color:rgba(226,192,141,.45)">${ic('tag')}${name}</span>`
  if (kind === 'stash') return `<span class="bgx2" style="border-style:dashed;color:rgba(255,255,255,.6);border-color:rgba(255,255,255,.3)">${ic('stash')}${name}</span>`
  const c = kind === 'remote' ? 'rgba(255,255,255,.7)' : color
  return `<span class="bgx2" style="color:${c};border-color:${c}66;background:${c}1f">${ic(kind === 'remote' ? 'cloud' : 'branch')}${name}${both ? ic('cloud') : ''}</span>`
}

// opts: count, H, sel (commit id), cols ('compact' hides name and hash), lw lane width,
// spine: width of the left cell. Badges and age sit left of the lanes, the subject right of them, so the first lane
// lands at a chosen x (the camera housing in the extended notch graph).
export function graphRows({ count = 9, H = 26, sel = 'r5', cols = 'compact', lw = 14, spine = 0 } = {}) {
  const list = [WIP, ...COMMITS].slice(0, count)
  const g = layoutGraph(list, { H, LW: lw, PAD: 6, colors: LANES.length })
  return list.map((c, i) => {
    const row = g.rows[i]
    const color = row.wip ? '#fff' : LANES[row.ci]
    const commit = COMMITS.find((x) => x.id === c.id)
    const who = commit ? PEOPLE[commit.who] : null
    const badges = commit ? commit.refs.map((r) => badge(r, color)).join('') : `<span class="bgx2" style="border-style:dashed;color:rgba(255,255,255,.7);border-color:rgba(255,255,255,.3)">6 changes</span>`
    const subject = commit ? commit.s : 'Uncommitted changes'
    const isSel = c.id === sel
    if (spine) {
      const av = `<span class="av" style="background:${who ? who.color : 'transparent'};${who ? '' : 'visibility:hidden'}">${who ? who.ini : ''}</span>`
      return `<div class="gr${isSel ? ' sel' : ''}" style="height:${H}px;padding-left:10px"><span class="gr-d" style="width:46px;text-align:left;flex:none">${commit ? agoShort(commit.min) : 'now'}</span><span class="gr-l" style="width:${spine}px">${badges}</span>${rowSvg(row, g, H)}${av}<span class="gr-s"><span class="gr-t${row.wip ? ' tx2' : ''}">${subject}</span></span></div>`
    }
    const tail = `<span class="av" style="background:${who ? who.color : 'transparent'};${who ? '' : 'visibility:hidden'}">${who ? who.ini : ''}</span>${cols === 'wide' ? `<span class="gr-n">${who ? who.short : ''}</span><span class="gr-h mono">${commit ? commit.sha : ''}</span>` : ''}<span class="gr-d">${commit ? agoShort(commit.min) : 'now'}</span>`
    return `<div class="gr${isSel ? ' sel' : ''}" style="height:${H}px">${rowSvg(row, g, H)}<span class="gr-s">${badges}<span class="gr-t${row.wip ? ' tx2' : ''}">${subject}</span></span>${tail}</div>`
  }).join('')
}

export const GRAPH_CSS = `
.gr{display:flex;align-items:center;gap:8px;padding-right:10px;position:relative;white-space:nowrap}
.gr.sel{background:rgba(10,132,255,.28)}
.gr.sel:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:#0a84ff}
.gr-l{flex:none;display:flex;justify-content:flex-end;gap:6px;overflow:hidden}
.gr-s{flex:1;min-width:0;display:flex;align-items:center;gap:6px;overflow:hidden}
.gr-t{overflow:hidden;text-overflow:ellipsis}
.gr-d{width:58px;text-align:right;color:rgba(255,255,255,.5);font-size:11.5px}
.gr-n{width:74px;color:rgba(255,255,255,.62);font-size:12px}
.gr-h{width:56px;color:rgba(255,255,255,.45);font-size:11.5px}
`
