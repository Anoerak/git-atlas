import { menuBar, hwNotch, scene, board, callout, title, ic } from './desktop.mjs'
import { KINDS, lead, trail, minimal, expanded } from './live.mjs'
import { spec } from './specs.mjs'

// Board 7. What macOS itself draws when the app starts an activity with ActivityKit. The placement is drawn from
// Apple's description (menu bar on a Mac with a notch, top edge on a Mac with a Dynamic Island) and has not been
// seen running yet: spike 0 checks it.

// A system activity in the menu bar: a pill that sits among the menu bar items, left of the status icons.
const pill = (k, text) => `<span class="sy-pill" style="color:${KINDS[k].color}">${KINDS[k].lead}<b>${text}</b></span>`

function menuBarWith(k, text) {
  const extra = pill(k, text)
  return menuBar({ badge: false, extra })
}

// A tile for one presentation: the same SwiftUI view the app draws in its notch, in the system's frame.
const tile = (x, y, w, label, text, inner) => `<div class="sy-t" style="left:${x}px;top:${y}px;width:${w}px"><div class="sy-b">${inner}</div><div class="zl"><b>${label}</b><span>${text}</span></div></div>`

const compactTile = (k) => `<div class="sy-c">${lead(k)}<span style="flex:1"></span>${trail(k)}</div>`
const minTile = (k) => `<div class="sy-m">${minimal(k)}</div>`
const expTile = (k) => `<div class="sy-e nt"><div class="in" style="position:static">${expanded(k, false)}</div></div>`

export function systemBoard() {
  const a = `${menuBarWith('ci', '2/5')}${hwNotch()}
${callout(1, '<b>Notch Mac: the menu bar.</b> The system puts the activity in the menu bar, left of the status icons. It does not use the notch.', 40, 76, 330)}
${callout(2, '<b>Click</b> opens the expanded view in a popover under the pill.', 1000, 76, 380)}`
  const dyn = `<div class="sy-dyn"><div class="sy-isl"><span class="sy-i" style="color:#e2a53a">${ic('spinner')}</span><span style="flex:1"></span><span class="sy-i" style="color:#e2a53a;font-size:12px"><b>2/5</b></span></div></div>
${callout(3, '<b>Mac with a Dynamic Island</b> (the new touch OLED MacBook Pro): the system draws the activity at the top edge, as on iPhone. Not our notch.', 40, 76, 640, 640)}`
  const tiles = `${tile(36, 100, 220, 'Compact', 'Leading and trailing. In the menu bar it becomes the pill.', compactTile('ci'))}
${tile(290, 100, 120, 'Minimal', 'One icon each when two activities run.', minTile('ci'))}
${spec(470, 104, 900, 'One set of views, two hosts', 'The activity views live in a Swift package that the app and the widget extension both link. The notch draws them in its own panel; the system draws them for an ActivityKit activity. A setting chooses Notch, Menu bar or Both: Notch on a Mac with a notch by default, Menu bar everywhere else. Where the system puts an activity of a Mac app has not been seen running yet; spike 0 checks it before anything else is built.')}
${tile(36, 250, 640, 'Expanded, push', 'The view of the notch, without the camera gap.', expTile('push'))}
${tile(730, 250, 640, 'Expanded, rebase', 'The title row and the two buttons are the same views.', expTile('conflict'))}`
  return board(
    scene(150, a),
    scene(150, `${menuBar()}${dyn}`, 'background:#171b24'),
    scene(600, `${tiles}${title('What the system draws from the same views', 'Compact, minimal and expanded: the three presentations ActivityKit asks for', 30)}`, 'background:#0d1016')
  )
}

export const SYSTEM_CSS = `
.sy-pill{display:inline-flex;align-items:center;gap:5px;height:24px;padding:0 9px;border-radius:12px;background:#000;font-size:12px}
.sy-pill b{color:#fff;font-weight:600}
.sy-dyn{position:absolute;left:0;right:0;top:0;height:39px;display:flex;justify-content:center}
.sy-isl{margin-top:4px;width:150px;height:30px;border-radius:15px;background:#000;display:flex;align-items:center;padding:0 12px}
.sy-i{display:inline-flex;align-items:center}
.sy-t{position:absolute;display:flex;flex-direction:column;gap:10px}
.sy-b{background:rgba(0,0,0,.34);border-radius:12px;padding:16px;display:flex;justify-content:center}
.sy-c{width:170px;height:34px;border-radius:17px;background:#000;display:flex;align-items:center;padding:0 14px;color:#fff;font-size:12px}
.sy-m{width:34px;height:34px;border-radius:17px;background:#000;display:flex;align-items:center;justify-content:center}
.sy-e.nt{position:relative;top:auto;filter:none;width:100%;background:#000;border-radius:22px;overflow:hidden;padding-bottom:10px}
.sy-e .hd{height:34px}
`
