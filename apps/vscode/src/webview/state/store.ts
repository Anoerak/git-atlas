import { initialState } from './app-state.ts'
import type { AppState } from './app-state.ts'

type Listener = () => void

export const state: AppState = initialState()

const listeners = new Map<keyof AppState, Set<Listener>>()
const dirty = new Set<Listener>()
let flushScheduled = false

function flush(): void {
  flushScheduled = false
  const run = [...dirty]
  dirty.clear()
  for (const listener of run) listener()
}

// Several updates in one tick call each listener once.
export function update(patch: Partial<AppState>): void {
  for (const key of Object.keys(patch) as (keyof AppState)[]) {
    if (state[key] === patch[key]) continue
    ;(state as unknown as Record<string, unknown>)[key] = patch[key]
    for (const listener of listeners.get(key) ?? []) dirty.add(listener)
  }
  if (dirty.size > 0 && !flushScheduled) {
    flushScheduled = true
    queueMicrotask(flush)
  }
}

export function watch(keys: (keyof AppState)[], listener: Listener): void {
  for (const key of keys) {
    const set = listeners.get(key) ?? new Set<Listener>()
    set.add(listener)
    listeners.set(key, set)
  }
}
