import type { Reviewer } from '../../core/pr/model/pull-detail.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { fillAvatarUrl } from '../dom/avatar.ts'
import { cloneTemplate, slot } from '../dom/template.ts'

const REVIEWER_TEXT: Record<Reviewer['state'], string> = {
  requested: 'Requested',
  approved: 'Approved',
  changesRequested: 'Changes',
  commented: 'Commented',
  dismissed: 'Dismissed',
}

const REVIEWER_TONE: Record<Reviewer['state'], string> = { requested: '', approved: 'good', changesRequested: 'bad', commented: '', dismissed: '' }

export function person(name: string, tail: string, avatarUrl = '', tone = ''): HTMLElement {
  const element = cloneTemplate('t-prp-person')
  if (avatarUrl === '') fillAvatar(slot(element, 'avatar'), name, '')
  else fillAvatarUrl(slot(element, 'avatar'), name, avatarUrl)
  slot(element, 'name').textContent = name
  const end = slot(element, 'tail')
  end.textContent = tail
  if (tone) end.dataset.tone = tone
  return element
}

export const reviewerRow = (who: Reviewer): HTMLElement => person(who.label, REVIEWER_TEXT[who.state], '', REVIEWER_TONE[who.state])
