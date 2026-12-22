import type { PullRequest } from '../model/pull-request.ts'
import { prState } from './pr-state.ts'
import type { PrState } from './pr-state.ts'
import type { SectionId } from '../model/settings.ts'

// A codicon id and, optionally, the id of a theme colour to tint it with.
export interface IconSpec {
  id: string
  color?: string
}

export const SECTION_ICONS: Record<SectionId, IconSpec> = {
  mine: { id: 'git-pull-request' },
  review: { id: 'eye' },
  waiting: { id: 'watch' },
  drafts: { id: 'git-pull-request-draft' },
  old: { id: 'history' },
}

export const REPO_ICON: IconSpec = { id: 'repo' }

// The one colour for "nothing here": an empty category, a notification that is already read.
export const DIM_COLOR = 'disabledForeground'

// Categories (sections, repositories, groups) keep the normal colour while they hold something and fade when they do not.
export function categoryIcon(icon: IconSpec, hasContent: boolean): IconSpec {
  return hasContent ? icon : { ...icon, color: DIM_COLOR }
}

export function sectionIcon(id: SectionId, count: number): IconSpec {
  return categoryIcon(SECTION_ICONS[id], count > 0)
}

const STATE_ICONS: Record<PrState, IconSpec> = {
  draft: { id: 'git-pull-request-draft', color: 'descriptionForeground' },
  waiting: { id: 'clock', color: 'charts.yellow' },
  changesRequested: { id: 'request-changes', color: 'charts.orange' },
  approved: { id: 'check-all', color: 'charts.green' },
  open: { id: 'git-pull-request' },
}

// One icon per pull request: where it is in its life. Checks are not in the icon, they are in the row text.
export function statusIcon(pr: PullRequest): IconSpec {
  return STATE_ICONS[prState(pr)]
}
