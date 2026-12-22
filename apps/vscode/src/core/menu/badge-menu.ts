import type { RefBadge } from '../model/ref.ts'
import type { AtlasAction } from '../protocol/actions.ts'
import { branchLabel, labelFields } from './branch-label.ts'
import type { MenuLabel } from './branch-label.ts'
import type { MenuContext, MenuItem } from './types.ts'

const run = (label: MenuLabel, action: AtlasAction, extra: Partial<MenuItem> = {}): MenuItem => ({ ...labelFields(label), command: { type: 'run', action }, ...extra })
const copy = (text: string): MenuItem => run('Copy name', { kind: 'copy', text }, { separator: true })

const notes = (from: string, context: MenuContext, extra: Partial<MenuItem> = {}): MenuItem => ({
  label: 'Release notes since here...',
  command: { type: 'release-notes', from, to: context.headName ?? 'HEAD' },
  ...extra,
})

function localMenu(badge: RefBadge, context: MenuContext): MenuItem[] {
  const current = context.headName ?? 'HEAD'
  const isCurrent = badge.kind === 'head'
  return [
    run('Checkout', { kind: 'checkout', ref: badge.label, refKind: 'branch' }, { disabled: isCurrent }),
    run(branchLabel('Merge into ', current, '...'), { kind: 'merge', ref: badge.label }, { disabled: isCurrent || !context.headName }),
    run(branchLabel('Rebase ', current, ' onto this...'), { kind: 'rebase', onto: badge.label }, { disabled: isCurrent || !context.headName }),
    { ...branchLabel('Interactive rebase ', current, ' onto this...'), disabled: isCurrent || !context.headName, command: { type: 'rebase-editor', onto: badge.label } },
    { ...branchLabel('Compare with ', current, ''), disabled: isCurrent, command: { type: 'compare', base: current, target: badge.label, mode: 'merge-base' } },
    notes(badge.label, context, { disabled: isCurrent }),
    run('Rename...', { kind: 'renameBranch', name: badge.label }, { separator: true }),
    run('Delete branch...', { kind: 'deleteBranch', name: badge.label, remote: null }, { danger: true, disabled: isCurrent }),
    copy(badge.label),
  ]
}

function remoteMenu(badge: RefBadge, context: MenuContext): MenuItem[] {
  const current = context.headName ?? 'HEAD'
  return [
    run('Checkout as local branch', { kind: 'checkout', ref: badge.label, refKind: 'remote' }),
    run(branchLabel('Merge into ', current, '...'), { kind: 'merge', ref: badge.label }, { disabled: !context.headName }),
    { ...branchLabel('Compare with ', current, ''), command: { type: 'compare', base: current, target: badge.label, mode: 'merge-base' } },
    notes(badge.label, context),
    run('Delete remote branch...', { kind: 'deleteBranch', name: badge.label, remote: badge.remote }, { separator: true, danger: true }),
    copy(badge.label),
  ]
}

function tagMenu(badge: RefBadge, context: MenuContext): MenuItem[] {
  return [
    run('Checkout (detached)', { kind: 'checkout', ref: badge.label, refKind: 'tag' }),
    notes(badge.label, context),
    run('Push tag', { kind: 'pushTag', name: badge.label }),
    run('Delete tag...', { kind: 'deleteTag', name: badge.label }, { danger: true, separator: true }),
    copy(badge.label),
  ]
}

function stashMenu(badge: RefBadge): MenuItem[] {
  return [
    run('Apply stash', { kind: 'stashApply', ref: badge.label }),
    run('Pop stash', { kind: 'stashPop', ref: badge.label }),
    run('Drop stash...', { kind: 'stashDrop', ref: badge.label }, { danger: true, separator: true }),
  ]
}

export function badgeMenu(badge: RefBadge, context: MenuContext): MenuItem[] {
  if (badge.kind === 'head' || badge.kind === 'local') return localMenu(badge, context)
  if (badge.kind === 'remote') return remoteMenu(badge, context)
  if (badge.kind === 'tag') return tagMenu(badge, context)
  return stashMenu(badge)
}
