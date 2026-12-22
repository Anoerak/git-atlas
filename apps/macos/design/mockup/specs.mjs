// A short block of facts under a board: sizes, behaviour and where each number comes from.
export const spec = (x, y, w, head, text) => `<div class="spc" style="left:${x}px;top:${y}px;width:${w}px"><b>${head}</b><span>${text}</span></div>`
export const specs = (y, items, x0 = 36, w = 420, gap = 40) => items.map(([h, t], i) => spec(x0 + i * (w + gap), y, w, h, t)).join('')

export const SPEC_CSS = `
.spc{position:absolute;font-size:12.5px;line-height:1.45;color:rgba(255,255,255,.62)}
.spc b{display:block;color:#fff;margin-bottom:3px}
.spc code{font-family:"SF Mono",ui-monospace,Menlo,monospace;font-size:11.5px;color:rgba(255,255,255,.8)}
`
