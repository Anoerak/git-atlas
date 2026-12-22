import { menuBar, notchShape, scene, board, callout, title } from './desktop.mjs'
import { lead, trail } from './live.mjs'
import { specs } from './specs.mjs'

// Board 16. Where the notch goes: the main display, over the hardware notch or as a drawn one. Display sizes, offsets
// and the 30 pt menu bar are what the pointer spike logged on 2026-12-16 (lid open, lid closed).
const MB = 30
const NW = 220
const FL = 64

const drawn = (cx) => notchShape(NW, MB, { er: 5, br: 11, flat: true, cx })

function compact(k, cx) {
  const body = `<div class="hd" style="height:${MB}px"><div class="fl" style="width:${FL - 9}px;justify-content:center">${lead(k)}</div><div class="cam"></div><div class="fl" style="flex:1;justify-content:center">${trail(k)}</div></div>`
  return notchShape(NW + 2 * FL, MB, { er: 5, br: 11, body, flat: true, cx })
}

const LID_OPEN = [
  { name: 'Built-in', w: 1800, h: 1169, x: 0, y: 0, main: true, notch: 'hardware' },
  { name: 'AW3423DWF', w: 3440, h: 1440, x: -1640, y: 1169 },
  { name: 'LG UltraFine, rotated', w: 1692, h: 3008, x: -3332, y: -399 },
]
const LID_CLOSED = [
  { name: 'AW3423DWF', w: 3440, h: 1440, x: 0, y: 0, main: true, notch: 'drawn' },
  { name: 'LG UltraFine, rotated', w: 1440, h: 2560, x: -1440, y: -621 },
]

// AppKit puts y upwards; the picture puts it downwards, so the top edge of a display is y + h.
function layout(ds, ox, oy, k = 0.095) {
  const top = Math.max(...ds.map((d) => d.y + d.h))
  const left = Math.min(...ds.map((d) => d.x))
  return ds.map((d) => {
    const x = ox + (d.x - left) * k
    const y = oy + (top - (d.y + d.h)) * k
    const w = d.w * k
    const h = d.h * k
    const bump = d.notch
      ? `<div class="pl-n ${d.notch}" style="left:${x + w / 2 - 11}px;top:${y}px"></div>`
      : ''
    return `<div class="pl-d${d.main ? ' main' : ''}" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px"><div class="pl-b"></div><b>${d.name}</b><span>${d.w} × ${d.h} pt</span>${d.main ? '<em>main display</em>' : ''}</div>${bump}`
  }).join('')
}

export function placementBoard() {
  const idle = `${menuBar({ h: MB })}${drawn(720)}${callout(1, '<b>Idle on a display without a notch:</b> a black shape 220 × 30 pt, the height of that display\'s menu bar, in the outline of the hardware one.', 36, 44, 480, 480)}`
  const run = `${menuBar({ h: MB, badge: true })}${compact('ci', 720)}${callout(2, '<b>With an activity:</b> the same 64 pt flanks as on the hardware notch. The 220 pt in the middle stays empty here too, so there is one layout on every display.', 36, 44, 480, 480)}`
  const open = `${layout(LID_OPEN, 80, 138)}${layout(LID_CLOSED, 800, 138)}
<div class="pl-h" style="left:80px;top:78px"><b>Lid open</b><span>The built-in display is the main display. The notch UI extends the hardware notch.</span></div>
<div class="pl-h" style="left:800px;top:78px"><b>Lid closed, docked</b><span>The AW3423DWF becomes the main display. The notch UI draws its own notch.</span></div>
${callout(3, '<b>It follows the main display</b>, the one with the menu bar, so the notch is always where the menu bar is. Which display that is changes with the lid.', 800, 392, 560, 560)}`
  const notes = specs(18, [
    ['The rule', 'The notch UI lives on the main display. A hardware notch is extended. Without one the app draws a 220 pt notch as tall as that display\'s menu bar (30 pt on the AW3423DWF, measured). Sizes are read afresh on every change: the hardware notch is 38 pt or 32 pt tall depending on the scaled mode.'],
    ['The option', 'On a display without a notch: <code>Draw one</code> (default) or <code>Menu bar item only</code>. Off removes the drawn notch, not the activities: with it off the activities go to the menu bar item and the system Live Activity. I drew it always visible, like the hardware one; "only while something runs" would be a third choice.'],
    ['When it moves', 'A display change fires several times, and the main display can flip to an external one for about 2 s while displays come back (measured). The notch moves after about 2.5 s without a change, so it does not jump to the external display and back when you reconnect.'],
  ])
  return board(
    scene(120, idle),
    scene(120, run),
    scene(440, `${open}${title('Where the notch goes', 'The main display, over the hardware notch or drawn when there is none', 8)}`),
    scene(220, notes),
  )
}

export const PLACEMENT_CSS = `
.pl-d{position:absolute;border:1px solid #3a4252;background:#171b23;border-radius:4px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:2px;font-size:11px;color:rgba(255,255,255,.62);text-align:center;overflow:hidden}
.pl-d b{color:#fff;font-weight:600;font-size:11.5px}
.pl-d em{font-style:normal;color:#4da3ff;font-weight:600;margin-top:2px}
.pl-d.main{border:2px solid #0a84ff}
.pl-b{position:absolute;left:0;right:0;top:0;height:4px;background:rgba(255,255,255,.18)}
.pl-n{position:absolute;width:22px;height:5px;background:#000;border-radius:0 0 3px 3px;z-index:3}
.pl-n.drawn{outline:1px dashed #4da3ff}
.pl-h{position:absolute;width:560px;font-size:12.5px;color:rgba(255,255,255,.62);line-height:1.4}
.pl-h b{display:block;color:#fff;font-size:13px}
`
