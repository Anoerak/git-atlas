// Tooltips drawn by the page. The native title tooltip does not always show inside a webview, so the first time the pointer
// reaches an element with a title, the text moves to data-tip and the title goes away; one tooltip shows after a short pause.
const SHOW_DELAY_MS = 450
const EDGE = 6
const GAP = 8

let tip: HTMLElement | null = null
let owner: HTMLElement | null = null
let timer: number | undefined

const INTERACTIVE = 'button, a, input, select, [role="button"], [role="tab"], [role="switch"], [role="radio"]'

// A control keeps the text of its title for screen readers: as its name when it shows no other text, otherwise as a description.
function keepForReaders(element: HTMLElement, title: string): void {
  if (!element.matches(INTERACTIVE)) return
  const own = element.dataset.tipName === '1'
  if (!own && (element.hasAttribute('aria-label') || element.hasAttribute('aria-labelledby'))) return
  const visible = element.textContent?.trim().toLowerCase() ?? ''
  element.dataset.tipName = '1'
  if (visible === '' || title.toLowerCase().includes(visible)) element.setAttribute('aria-label', title)
  else element.setAttribute('aria-description', title)
}

function textOf(element: HTMLElement): string {
  const title = element.getAttribute('title')
  if (title !== null) {
    element.removeAttribute('title')
    if (title === '') delete element.dataset.tip
    else {
      element.dataset.tip = title
      keepForReaders(element, title)
    }
  }
  return element.dataset.tip ?? ''
}

function hide(): void {
  window.clearTimeout(timer)
  tip?.classList.remove('is-visible')
  owner = null
}

function place(target: HTMLElement, box: HTMLElement): void {
  const rect = target.getBoundingClientRect()
  const left = Math.min(Math.max(EDGE, rect.left + rect.width / 2 - box.offsetWidth / 2), document.documentElement.clientWidth - box.offsetWidth - EDGE)
  const below = rect.bottom + GAP
  const fits = below + box.offsetHeight + EDGE <= document.documentElement.clientHeight
  box.style.left = `${left}px`
  box.style.top = `${fits ? below : Math.max(EDGE, rect.top - GAP - box.offsetHeight)}px`
}

function show(target: HTMLElement): void {
  const text = textOf(target)
  if (!text || !target.isConnected) return
  tip ??= Object.assign(document.createElement('div'), { className: 'ui-tip', role: 'tooltip' })
  if (!tip.isConnected) document.body.append(tip)
  tip.textContent = text
  place(target, tip)
  tip.classList.add('is-visible')
}

function reach(target: HTMLElement, delay: number): void {
  if (target === owner) return
  hide()
  owner = target
  if (!textOf(target)) return
  timer = window.setTimeout(() => show(target), delay)
}

export function installTooltips(): void {
  document.addEventListener('mouseover', (event) => {
    const target = (event.target as Element).closest<HTMLElement>('[title], [data-tip]')
    if (target) reach(target, SHOW_DELAY_MS)
    else hide()
  })
  document.addEventListener('mouseleave', hide)
  document.addEventListener('mousedown', hide, true)
  document.addEventListener('keydown', hide, true)
  document.addEventListener('scroll', hide, true)
  window.addEventListener('blur', hide)
  // Keyboard users get the tooltip at once.
  document.addEventListener('focusin', (event) => {
    const target = (event.target as Element).closest<HTMLElement>('[title], [data-tip]')
    if (target?.matches(':focus-visible')) reach(target, 0)
  })
}
