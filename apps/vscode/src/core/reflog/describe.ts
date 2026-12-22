import type { ReflogKind } from '../model/reflog.ts'
import { checkoutMove } from './parse.ts'

export const KIND_LABEL: Record<ReflogKind, string> = {
  commit: 'Commit',
  amend: 'Amend',
  merge: 'Merge',
  pull: 'Pull',
  rebase: 'Rebase',
  reset: 'Reset',
  'cherry-pick': 'Cherry-pick',
  revert: 'Revert',
  checkout: 'Checkout',
  other: 'Other',
}

const AFTER_COLON = /^[^:]*: ?/
const REBASE_PART = /^[^(]*\((\w+)\): ?(.*)$/

// The reflog subject without the words the kind label already says.
export function entryText(kind: ReflogKind, subject: string): string {
  if (kind === 'checkout') {
    const move = checkoutMove(subject)
    return move ? `${shortName(move.from)} → ${shortName(move.to)}` : subject
  }
  if (kind === 'rebase') {
    const match = REBASE_PART.exec(subject)
    return match ? `${match[1]}: ${match[2]}` : subject
  }
  if (kind === 'merge' && subject.startsWith('merge ')) return subject.slice('merge '.length)
  return AFTER_COLON.test(subject) ? subject.replace(AFTER_COLON, '') : subject
}

const shortName = (name: string): string => (/^[0-9a-f]{40}$/.test(name) ? name.slice(0, 7) : name)
