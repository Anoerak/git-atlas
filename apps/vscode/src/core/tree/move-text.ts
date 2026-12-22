import { shortHash } from '../model/commit.ts'
import type { MovePlan } from '../model/move.ts'

export const moveTitle = (plan: MovePlan): string => `Move ${plan.branch} to ${shortHash(plan.to)}`

export const isForward = (plan: MovePlan): boolean => plan.kind === 'forward'

// The checked-out branch is moved with a merge, so it can only go forward; anything else is a reset.
export const isBlocked = (plan: MovePlan): boolean => plan.kind === 'same' || (plan.current && plan.kind !== 'forward')

const commits = (count: number): string => `${count} ${count === 1 ? 'commit' : 'commits'}`

export function headline(plan: MovePlan): { tone: 'ok' | 'warn'; text: string; note: string } {
  if (plan.kind === 'forward') return { tone: 'ok', text: 'Fast-forward', note: 'the branch only moves ahead' }
  if (plan.kind === 'back') return { tone: 'warn', text: 'Moves the branch back', note: `${commits(plan.leaveCount)} would no longer be on it` }
  if (plan.kind === 'diverged') return { tone: 'warn', text: 'Not a fast-forward', note: `${commits(plan.leaveCount)} would no longer be on it` }
  return { tone: 'warn', text: 'The branch is already here', note: '' }
}

export function checkoutRow(plan: MovePlan): string {
  if (!plan.current) return 'Not checked out here, so your working tree is not touched'
  if (plan.kind === 'forward') return 'The branch is checked out, so your files are updated. Uncommitted changes are kept, and git stops if they are in the way.'
  return 'The branch is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere.'
}

export function upstreamRow(plan: MovePlan): string | null {
  const { upstream } = plan
  if (!upstream) return null
  const stays = `${upstream.name} stays at ${shortHash(upstream.hash)}`
  return plan.kind === 'forward' && upstream.hash === plan.from ? `${stays}, the branch will be ${plan.addCount} ahead of it` : stays
}

export function listHeading(plan: MovePlan): string {
  return plan.kind === 'forward' ? `${commits(plan.addCount)} ${plan.addCount === 1 ? 'is' : 'are'} added to the branch` : `${commits(plan.leaveCount)} would leave the branch, and stay in the reflog for a while`
}

export const oldPositionNote = (plan: MovePlan): string => `The old position, ${shortHash(plan.from)}, stays in the branch reflog.`
export const confirmLabel = (plan: MovePlan): string => (isForward(plan) ? 'Move branch' : 'Move branch anyway')
