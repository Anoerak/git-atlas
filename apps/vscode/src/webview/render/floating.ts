import { byId } from '../dom/template.ts'

const EDGE = 8
const GAP = 6

export type Side = 'below' | 'right'

const clamp = (value: number, min: number, max: number): number => Math.max(min, Math.min(value, max))

// Puts a card next to an element: under it (or over it when there is no room), or beside it. It always stays inside the page.
export function placeFloating(element: HTMLElement, anchor: DOMRect, x: number, side: Side = 'below'): void {
  element.style.visibility = 'hidden'
  byId('card-host').append(element)
  const { width, height } = element.getBoundingClientRect()
  const maxLeft = window.innerWidth - EDGE - width
  const maxTop = window.innerHeight - EDGE - height
  let left = clamp(x, EDGE, maxLeft)
  let top = anchor.bottom + GAP
  if (side === 'right') {
    left = anchor.right + GAP + width <= window.innerWidth - EDGE ? anchor.right + GAP : anchor.left - GAP - width
    top = anchor.top
  } else if (top + height > window.innerHeight - EDGE) top = anchor.top - GAP - height
  element.style.left = `${clamp(left, EDGE, maxLeft)}px`
  element.style.top = `${clamp(top, EDGE, maxTop)}px`
  element.style.visibility = ''
}

export function clearFloating(selector: string): void {
  for (const element of byId('card-host').querySelectorAll(selector)) element.remove()
}
