import type { BadgeKind, RefBadge } from '../../core/model/ref.ts'
import { cloneTemplate, setIcon } from '../dom/template.ts'

const BADGE_ICON: Record<BadgeKind, string> = { head: 'branch', local: 'branch', remote: 'cloud', tag: 'tag', stash: 'stash' }
const BADGE_CLASS: Partial<Record<BadgeKind, string>> = { head: 'ui-badge--head', remote: 'ui-badge--remote', tag: 'ui-badge--tag', stash: 'ui-badge--stash' }

export function createBadge(badge: RefBadge, color: number): HTMLElement {
  const element = cloneTemplate('t-badge')
  const kindClass = BADGE_CLASS[badge.kind]
  if (kindClass) element.classList.add(kindClass)
  element.style.setProperty('--tint', `var(--ga-lane-${color < 0 ? 0 : color})`)
  setIcon(element.querySelector('.ui-icon')!, BADGE_ICON[badge.kind])
  element.querySelector('.ui-badge__label')!.textContent = badge.label
  element.querySelector('.ui-badge__cloud')!.toggleAttribute('hidden', !badge.both)
  return element
}
