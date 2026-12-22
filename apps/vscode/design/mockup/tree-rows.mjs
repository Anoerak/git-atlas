import { COMMITS, PEOPLE, agoShort } from './data.mjs'
import { layoutGraph } from './layout.mjs'
import { THEMES, alpha } from './theme.mjs'
import { ic } from './icons.mjs'
import { byId } from './facts.mjs'

export const T = THEMES.dark
export const PAL = T.lanes
export const H = 28
const SEP_H = 22
const ICON = { head: 'branch', local: 'branch', remote: 'cloud', tag: 'tag', stash: 'stash' }

export function badgeHtml([kind, label, both], col, fade = '') {
  const tint = kind === 'tag' ? PAL[3] : col
  const style = kind === 'head' ? 'color:#fff' : kind === 'stash' ? `color:${T.mut}` : `color:${tint};background:${alpha(tint, kind === 'remote' ? 0.1 : 0.17)};border-color:${alpha(tint, 0.45)}`
  const cls = kind === 'head' ? ' head' : kind === 'stash' ? ' stash' : ''
  return `<span class="bg${cls}${fade === label ? ' ghosted' : ''}" style="${style}">${ic(ICON[kind])}<span>${label}</span>${both ? ic('cloud') : ''}</span>`
}

export const avatar = (p) => `<span class="av" style="background:${p.color}">${p.ini}</span>`

export const ALL = [{ type: 'wip' }, ...COMMITS.map((c) => ({ type: 'commit', id: c.id }))]

function nodeSvg(l, lay, { sel, run, faded }) {
  const col = l.wip ? T.dim : PAL[l.ci]
  const cx = lay.X(l.col), cy = H / 2
  const fill = l.wip || l.merge ? (sel ? T.sel : T.bg) : col
  const halo = l.id === 'r5' || sel ? `<circle cx="${cx}" cy="${cy}" r="9" fill="${alpha(col, 0.26)}"/>` : ''
  const body = run
    ? `<rect x="${cx - 7}" y="${cy - 5}" width="14" height="10" rx="4" fill="${T.bg}" stroke="${col}" stroke-width="1.6"/><circle cx="${cx - 3}" cy="${cy}" r=".9" fill="${col}"/><circle cx="${cx}" cy="${cy}" r=".9" fill="${col}"/><circle cx="${cx + 3}" cy="${cy}" r=".9" fill="${col}"/>`
    : `<circle cx="${cx}" cy="${cy}" r="${l.merge ? 4.5 : 5}" fill="${fill}" stroke="${l.wip || l.merge ? col : 'none'}" stroke-width="2"${l.wip ? ' stroke-dasharray="2 2"' : ''}/>`
  return `<g${faded ? ' opacity=".3"' : ''}>${halo}${body}</g>`
}

function lanePaths(segs, focusCi, dimAll) {
  const by = new Map()
  segs.forEach((s) => by.set(s.dashed ? 'dash' : String(s.ci), (by.get(s.dashed ? 'dash' : String(s.ci)) ?? '') + s.d))
  return [...by].map(([key, d]) => key === 'dash'
    ? `<path d="${d}" stroke="${T.dim}" stroke-width="2" fill="none" stroke-dasharray="3 3"/>`
    : `<path d="${d}" stroke="${PAL[+key]}" stroke-width="2" fill="none" stroke-linecap="round"${dimAll || (focusCi !== undefined && +key !== focusCi) ? ' stroke-opacity=".2"' : ''}/>`).join('')
}

function authorsOf(ids) {
  const people = [...new Set(ids.map((id) => byId[id].who))].map((k) => PEOPLE[k])
  const stack = people.map((p) => `<span class="av st2" style="background:${p.color}">${p.ini}</span>`).join('')
  return `${stack}<span class="sj">${people[0].short}${people.length > 1 ? ` +${people.length - 1}` : ''}</span>`
}

// Entries: {type:'wip'} | {type:'commit', id} | {type:'run', id, ids:[newest..oldest]} | {type:'sep', label, count}
// Options: sel, hover, drop, focus (Set of ids at full strength) + focusEnd (last row of the lane), pinned (Set), fade (badge label)
export function buildRows(entries, o = {}) {
  const inner = new Map()
  const list = []
  entries.forEach((e) => {
    if (e.type === 'wip') list.push({ id: 'wip', p: ['r5'], wip: true })
    else if (e.type === 'commit') list.push({ id: e.id, p: byId[e.id].p })
    else if (e.type === 'run') {
      e.ids.forEach((x) => inner.set(x, e.id))
      list.push({ id: e.id, p: byId[e.ids[e.ids.length - 1]].p })
    }
  })
  list.forEach((c) => (c.p = c.p.map((x) => inner.get(x) ?? x)))
  const lay = layoutGraph(list, { H, LW: 14, PAD: 8, colors: PAL.length })
  const ci = Object.fromEntries(lay.rows.map((l) => [l.id, l.ci]))
  const focusCi = o.focus ? ci.r5 : undefined
  const endAt = o.focusEnd ? list.findIndex((c) => c.id === o.focusEnd) : list.length
  let n = 0
  const html = entries.map((e) => {
    if (e.type === 'sep') {
      const tops = lay.rows[n].segs.filter((s) => /^M[\d.]+ 0[VC]/.test(s.d))
      const lines = tops.map((s) => `<path d="M${parseFloat(s.d.slice(1))} 0V${SEP_H}" stroke="${s.dashed ? T.dim : PAL[s.ci]}" stroke-width="2" fill="none"/>`).join('')
      return `<div class="dsep"><svg class="g" width="${lay.width}" height="${SEP_H}" aria-hidden="true">${lines}</svg><span>${e.label}</span><i></i><em>${e.count}</em></div>`
    }
    const at = n
    const l = lay.rows[n++]
    const rid = e.type === 'wip' ? 'wip' : e.id
    const faded = o.focus && !o.focus.has(rid)
    const sel = o.sel === rid
    const cls = ['row', sel && 'sel', o.hover === rid && 'hv', o.drop === rid && 'drop', faded && 'dm', e.type === 'run' && 'run'].filter(Boolean).join(' ')
    const svg = `<svg class="g" width="${lay.width}" height="${H}" aria-hidden="true">${lanePaths(l.segs, focusCi, o.focus && at > endAt)}${nodeSvg(l, lay, { sel, run: e.type === 'run', faded })}</svg>`
    if (e.type === 'wip') {
      return `<button class="${cls}">${svg}<span class="rt"><span class="rt1"><span class="sj w wn">Uncommitted changes</span><span class="mt">2 staged · 3 changed · 1 untracked</span></span></span><span class="col-a"></span><span class="col-d"></span><span class="col-h sha"></span></button>`
    }
    if (e.type === 'run') {
      const newest = byId[e.ids[0]]
      const subjects = e.ids.map((id) => byId[id].s).join(' · ')
      const expand = o.hover === e.id ? `<span class="rn-x">${ic('expand')}Expand</span>` : ''
      return `<button class="${cls}">${svg}<span class="rt"><span class="rt1"><span class="rn-l">${ic('dots')}${e.ids.length} plain commits</span><span class="mt">${subjects}</span>${expand}</span></span><span class="col-a">${authorsOf(e.ids)}</span><span class="col-d">${agoShort(newest.min)}</span><span class="col-h sha">${newest.sha}</span></button>`
    }
    const c = byId[e.id], col = PAL[l.ci]
    const pin = o.pinned?.has(e.id) ? `<span class="pn">${ic('pin')}</span>` : ''
    const badges = c.refs.map((r) => badgeHtml(r, col, o.fade)).join('')
    return `<button class="${cls}">${svg}<span class="rt"><span class="rt1">${pin}${badges}<span class="sj">${c.s}</span></span></span><span class="col-a">${avatar(PEOPLE[c.who])}<span class="sj">${PEOPLE[c.who].short}</span></span><span class="col-d">${agoShort(c.min)}</span><span class="col-h sha">${c.sha}</span></button>`
  }).join('')
  return { html, gw: lay.width, ci }
}
