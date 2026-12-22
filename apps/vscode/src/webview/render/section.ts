import { cloneFragment, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'

export interface SectionOptions {
  id: string
  title: string
  count: number
  tools?: HTMLElement[]
  body: HTMLElement[]
  // t-section for panels, t-nav-section for the branch navigator.
  template?: 't-section' | 't-nav-section'
}

export function iconButton(icon: string, title: string, onClick: () => void): HTMLElement {
  const button = cloneTemplate('t-icon-button')
  setIcon(button, icon)
  button.title = title
  button.setAttribute('aria-label', title)
  button.addEventListener('click', (event) => {
    event.stopPropagation()
    onClick()
  })
  return button
}

// Returns the section header and its body as siblings, ready to append to a list.
export function createSection(options: SectionOptions): { nodes: Node[]; body: HTMLElement } {
  const fragment = cloneFragment(options.template ?? 't-section')
  const header = fragment.firstElementChild as HTMLElement
  const body = slot(fragment, 'body')
  header.dataset.sectionId = options.id
  header.classList.toggle('is-collapsed', state.collapsed.includes(options.id))
  slot(header, 'title').textContent = options.title
  header.querySelector<HTMLElement>('.ui-section__title')!.title = `${options.title}: collapse or expand`
  slot(header, 'count').textContent = String(options.count)
  slot(header, 'tools').append(...(options.tools ?? []))
  body.append(...options.body)
  return { nodes: [...fragment.childNodes], body }
}

export function toggleSectionOf(element: HTMLElement): string[] {
  const header = element.closest<HTMLElement>('[data-section-id]')
  if (!header) return state.collapsed
  const id = header.dataset.sectionId!
  const collapsed = header.classList.toggle('is-collapsed')
  return collapsed ? [...state.collapsed, id] : state.collapsed.filter((item) => item !== id)
}
