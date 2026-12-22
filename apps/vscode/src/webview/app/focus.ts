import { BASE_NAMES, baseTip, focusKeys, focusSet } from '../../core/graph/focus.ts'
import type { FocusState } from '../state/app-state.ts'
import { WIP_HASH } from '../../core/model/graph.ts'
import type { RefBadge } from '../../core/model/ref.ts'
import { state, update } from '../state/store.ts'

export interface FocusPlan {
  focus: FocusState
  // How many commits are lit, and the branch they are measured against.
  count: number
  base: string | null
}

let memo: { source: ReadonlySet<string>; keys: Set<string> } | null = null

// The lane keys of the focused branch, computed once per focus.
export function focusLanes(): ReadonlySet<string> | null {
  const focus = state.focus
  if (!focus) return null
  if (memo?.source !== focus.hashes) memo = { source: focus.hashes, keys: focusKeys(focus.hashes) }
  return memo.keys
}

// The commits that belong to the branch a badge names, found from the row the badge sits on.
export function planFocus(badge: RefBadge, tip: string, kept: boolean): FocusPlan | null {
  const rows = state.graph?.rows
  const refs = state.refs
  if (!rows || !refs || badge.kind === 'tag' || badge.kind === 'stash') return null
  const base = baseTip(refs)
  const hashes = focusSet(rows, tip, base?.hash ?? null, badge.kind === 'head')
  const lit = hashes.has(WIP_HASH) ? hashes.size - 1 : hashes.size
  const own = base !== null && base.hash !== tip && !BASE_NAMES.includes(badge.label)
  return { focus: { label: badge.label, hashes, kept }, count: lit, base: own ? base.name : null }
}

export function setFocus(focus: FocusState | null): void {
  update({ focus })
}

export function keepFocus(): void {
  if (state.focus && !state.focus.kept) update({ focus: { ...state.focus, kept: true } })
}

export function clearFocus(): void {
  if (state.focus) update({ focus: null })
}
