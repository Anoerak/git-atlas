import type { CompareMode } from '../../core/model/compare.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { loadCompare } from './loader.ts'

const DEFAULT_BASES = ['origin/main', 'origin/master', 'main', 'master']

export function openCompare(base: string, target: string, mode: CompareMode): void {
  update({ view: 'compare', pendingCompare: null, compare: { base, target, mode, data: null, loading: true, preview: null } })
  void loadCompare()
}

// First visit to the Compare tab: the current branch against the default branch.
export function ensureCompareDefaults(): void {
  const { base, target, mode } = state.compare
  if (base && target) return
  const refs = state.refs
  const current = refs?.head.name ?? 'HEAD'
  const names = new Set([...(refs?.branches ?? []), ...(refs?.remotes ?? [])].map((ref) => ref.name))
  const fallback = DEFAULT_BASES.find((name) => names.has(name) && name !== current) ?? null
  if (!fallback) {
    update({ compare: { ...state.compare, target: current } })
    return
  }
  update({ compare: { base: fallback, target: current, mode, data: null, loading: true, preview: null } })
  void loadCompare()
}

export function setCompareMode(mode: CompareMode): void {
  update({ compare: { ...state.compare, mode } })
  void loadCompare()
}

export function swapCompare(): void {
  const { base, target } = state.compare
  update({ compare: { ...state.compare, base: target, target: base } })
  void loadCompare()
}

export async function pickCompareSide(side: 'base' | 'target'): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const title = side === 'base' ? 'Compare from (base)' : 'Compare to'
  const picked = await request('pick', { repo, request: { kind: 'ref', title, exclude: null } })
  if (typeof picked !== 'string') return
  update({ compare: { ...state.compare, [side]: picked } })
  void loadCompare()
}
