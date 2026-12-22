import { middleShorten } from '../../core/format/shorten.ts'

const overflows = (label: HTMLElement): boolean => label.scrollWidth > label.clientWidth

// Shows the most of `full` that fits the label, cut from the middle.
function fit(label: HTMLElement, target: HTMLElement, full: string): void {
  let low = 1
  let high = full.length - 1
  while (low < high) {
    const middle = Math.ceil((low + high) / 2)
    target.textContent = middleShorten(full, middle)
    if (overflows(label)) high = middle - 1
    else low = middle
  }
  target.textContent = middleShorten(full, low)
}

// A branch name can be longer than the menu. It is shortened until its row fits, and the full row text goes to the tooltip.
// The menu must be in the page, so the widths are real.
export function fitLabels(menu: HTMLElement): void {
  for (const label of menu.querySelectorAll<HTMLElement>('.ui-menu__label')) {
    const strong = label.querySelector('b')
    const target = strong ?? label
    const full = target.dataset.full
    if (full === undefined || !overflows(label)) continue
    const whole = label.textContent ?? full
    fit(label, target, full)
    label.closest<HTMLElement>('.ui-menu__item')!.title = whole
  }
}
