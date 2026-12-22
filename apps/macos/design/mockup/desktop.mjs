import { ic, SPRITE } from './icons.mjs'
import { SPRITE_EXTRA } from './icons-extra.mjs'
import { AUTHORS, STATE_ICON, STATE_TEXT, CI_ICON } from './data-prs.mjs'

export { ic }

// Geometry measured on the real display: 1800 x 1169 pt, notch 220 x 38 pt, menu bar 39 pt. A board shows the
// middle 1440 pt of the width at 1:1, so the notch is centred at x = 720.
export const NOTCH_W = 220
export const NOTCH_H = 38
export const CX = 720

export const stIcon = (state, extra = '') => `<svg class="ic c-${state} ${extra}" aria-hidden="true"><use href="#i-${STATE_ICON[state]}"/></svg>`
export const ciIcon = (ci, extra = '') => `<svg class="ic k-${ci} ${extra}" aria-hidden="true"><use href="#i-${CI_ICON[ci]}"/></svg>`
export const avatar = (who) => `<span class="av" style="background:${AUTHORS[who].color}">${AUTHORS[who].ini}</span>`
export const stateText = (state) => STATE_TEXT[state]

export function menuBar({ app = 'Code', on = '', badge = false, extra = '', h = 0 } = {}) {
  const me = `<span class="me ${on ? 'on' : ''}">${ic('atlas')}${badge ? '<i class="dotc"></i>' : ''}</span>`
  return `<div class="mb"${h ? ` style="height:${h}px"` : ''}><b>${app}</b><span>Window</span><span>Help</span><span class="gap"></span>${extra}${me}<span class="sx">${ic('wifi')}${ic('battery')}</span><span>Wed 16 Dec  06:42</span></div>`
}

export const hwNotch = (cx = CX) => `<div class="hw" style="left:${cx - 110}px"></div>`

// The shape grows out of the hardware notch: small outward ears at the top, rounded body below.
export function notchShape(W, H, { er = 9, br = 24, body = '', flat = false, extra = '', cx = CX } = {}) {
  const d = `M0 0H${W}C${W - er * 0.55} 0 ${W - er} ${er * 0.45} ${W - er} ${er}V${H - br}C${W - er} ${H - br * 0.45} ${W - er - br * 0.55} ${H} ${W - er - br} ${H}H${er + br}C${er + br * 0.55} ${H} ${er} ${H - br * 0.45} ${er} ${H - br}V${er}C${er} ${er * 0.45} ${er * 0.55} 0 0 0Z`
  return `<div class="nt${flat ? ' flat' : ''}" style="left:${cx - W / 2}px;width:${W}px;height:${H}px${extra}"><svg class="bgx" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" aria-hidden="true"><path d="${d}" fill="#000"/></svg><div class="in" style="left:${er}px;right:${er}px">${body}</div></div>`
}

export const scene = (h, inner, style = '') => `<div class="scene" style="height:${h}px;${style}">${inner}</div>`

export const board = (...scenes) => `${SPRITE}${SPRITE_EXTRA}<div class="board">${scenes.join('')}</div>`

export const callout = (n, text, x, y, w = 270, maxW = 290) => `<div class="cap" style="left:${x}px;top:${y}px;width:${w}px;max-width:${maxW}px"><i>${n}</i><span>${text}</span></div>`

export const title = (text, sub, y = 70) => `<div class="ttl" style="top:${y}px">${text}</div><div class="sub2" style="top:${y + 30}px">${sub}</div>`
