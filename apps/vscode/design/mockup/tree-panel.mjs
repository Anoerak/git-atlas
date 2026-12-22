import { PEOPLE, ago, absolute, fileObj } from './data.mjs'
import { ic } from './icons.mjs'
import { btn } from './views.mjs'
import { byId } from './facts.mjs'
import { PAL, badgeHtml } from './tree-rows.mjs'

const fileLine = (f) => `<button class="fi in"><span class="st ${f.st}">${f.st}</span><span class="fn ${f.st === 'D' ? 'D' : ''}">${f.name}</span><span class="fd">${f.dir}</span><span class="num"><span class="a">+${f.add}</span><span class="d">−${f.del}</span></span></button>`

// Right-hand detail panel of the editor tab for one commit, same markup the interactive boards fill in.
export function panelHtml(id, { pin = '' } = {}) {
  const c = byId[id], p = PEOPLE[c.who]
  const files = c.files.map(fileObj)
  const dirs = []
  files.forEach((f) => {
    let g = dirs.find((x) => x.dir === f.dir)
    if (!g) dirs.push((g = { dir: f.dir || './', files: [] }))
    g.files.push(f)
  })
  const parent = byId[c.p[0]]
  const pinBar = pin ? `<div class="pinbar">${ic('pin')}<span><b>Pinned</b><br>${pin}</span>${btn('x', 'Unpin')}</div>` : ''
  return `<div class="dpn">${pinBar}<div class="dt"><div class="dt-b" style="padding-top:14px"><div style="display:flex;gap:6px;margin-bottom:8px">${c.refs.map((r) => badgeHtml(r, PAL[0])).join('')}</div><div class="dt-s" style="font-size:15px">${c.s}</div>${c.body ? `<div class="dt-m" style="white-space:pre-line;-webkit-line-clamp:7">${c.body}</div>` : ''}
<div class="dt-a" style="margin-top:14px"><span class="av" style="background:${p.color};width:24px;height:24px;font-size:10px;line-height:24px">${p.ini}</span><span><b>${p.name}</b><br>${absolute(c.min)} · ${ago(c.min)}</span></div>
<div class="dt-a"><span class="chip mono">${ic('commit')}${c.sha}</span>${btn('copy', 'Copy full hash')}<span class="chip">parent <span class="mono">${parent ? parent.sha : 'none'}</span></span></div></div></div>
<div class="fh"><b>${files.length} files changed</b><span class="num"><span class="a" style="color:var(--add)">+${files.reduce((a, f) => a + f.add, 0)}</span><span class="d" style="color:var(--del)">−${files.reduce((a, f) => a + f.del, 0)}</span></span><span class="sp"></span>${btn('list', 'List view')}${btn('tree', 'Tree view', 'hl')}${btn('compare', 'Compare with working tree')}</div>
<div class="fl">${dirs.map((g) => `<span class="fi dir" style="height:24px;color:var(--mut);font-size:11.5px">${ic('folder')}${g.dir}</span>${g.files.map(fileLine).join('')}`).join('')}</div></div>`
}
