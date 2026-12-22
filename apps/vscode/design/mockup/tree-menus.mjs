import { ic } from './icons.mjs'
import { byId } from './facts.mjs'

const row = (label, { kbd = '', cls = '', fresh = false, sub = false, note = '' } = {}) =>
  `<div class="mi ${cls}">${label}${note ? `<small>${note}</small>` : ''}${fresh ? '<span class="nw">new</span>' : ''}${kbd ? `<kbd>${kbd}</kbd>` : ''}${sub ? ic('chev-r') : ''}</div>`
const sep = '<div class="ms"></div>'
const CURRENT = '<b>feature/rate-limiter</b>'

// Commit context menu with the four new entries (ideas 5 to 8), and the cherry-pick submenu open.
export function commitMenu(id, x, y) {
  const c = byId[id]
  const top = y
  const sub = y + 5 + 22 + 78 + 11 + 104 + 11 + 26 + 11 + 26 - 5
  const targets = [
    ['main', 'already has it'], ['feature/rate-limiter', 'already has it'], ['fix/pagination-offset', 'already has it'],
    ['release/2.7', ''], ['feature/oauth-device-flow', ''],
  ]
  const submenu = `<div class="menu" style="left:${x + 294}px;top:${sub}px;width:300px"><div class="mh">Cherry-pick <span class="mono" style="text-transform:none">${c.sha}</span> onto</div>${targets.map(([name, note]) => row(name, { cls: note ? 'dis' : name === 'release/2.7' ? 'hv' : '', note })).join('')}</div>`
  return `<div class="menu" style="left:${x}px;top:${top}px">
<div class="mh">Commit <span class="mono" style="text-transform:none">${c.sha}</span></div>
${row('Checkout commit (detached)…')}${row('Create branch here…', { kbd: 'B' })}${row('Create tag here…', { kbd: 'T' })}
${sep}${row(`Merge into ${CURRENT}…`)}${row(`Rebase ${CURRENT} onto this…`)}${row('Cherry-pick…')}${row('Revert…')}
${sep}${row(`Reset ${CURRENT} to here`, { sub: true })}
${sep}${row('Where did this go?…', { fresh: true })}${row('Cherry-pick onto branch', { fresh: true, sub: true, cls: 'hv' })}${row('Move branch here', { fresh: true, sub: true })}${row('Pin commit', { fresh: true, kbd: 'P' })}
${sep}${row('Compare with HEAD')}${row('Compare with working tree')}${row('Select for compare', { kbd: '⌥ click' })}
${sep}${row('Copy commit hash', { kbd: '⌘C' })}${row('Copy message')}${row('Open on remote')}
</div>${submenu}`
}
