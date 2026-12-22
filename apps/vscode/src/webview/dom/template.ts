// Markup lives in templates/index.html; these helpers clone and fill it.

export function cloneTemplate(id: string): HTMLElement {
  const template = document.getElementById(id)
  if (!(template instanceof HTMLTemplateElement)) throw new Error(`Missing template ${id}`)
  return template.content.firstElementChild!.cloneNode(true) as HTMLElement
}

export function cloneFragment(id: string): DocumentFragment {
  const template = document.getElementById(id)
  if (!(template instanceof HTMLTemplateElement)) throw new Error(`Missing template ${id}`)
  return template.content.cloneNode(true) as DocumentFragment
}

export function slot<T extends HTMLElement = HTMLElement>(root: ParentNode, name: string): T {
  const element = root.querySelector<T>(`[data-slot="${name}"]`)
  if (!element) throw new Error(`Missing slot ${name}`)
  return element
}

export function maybeSlot<T extends HTMLElement = HTMLElement>(root: ParentNode, name: string): T | null {
  return root.querySelector<T>(`[data-slot="${name}"]`)
}

export function setText(root: ParentNode, name: string, text: string): void {
  slot(root, name).textContent = text
}

export function setIcon(svg: Element, name: string): void {
  svg.querySelector('use')?.setAttribute('href', `#i-${name}`)
}

export function byId<T extends HTMLElement = HTMLElement>(id: string): T {
  const element = document.getElementById(id)
  if (!element) throw new Error(`Missing element #${id}`)
  return element as T
}
