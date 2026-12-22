export interface Range {
  min: number
  max: number
  step: number
}

export const PAGE_SIZE: Range = { min: 50, max: 5000, step: 50 }
// The built-in Git extension has no limit; a pause under ten seconds would hammer the remote.
export const AUTOFETCH_PERIOD: Range = { min: 10, max: 3600, step: 30 }
export const FOLD_BELOW: Range = { min: 400, max: 3000, step: 50 }
export const RUN_LENGTH: Range = { min: 2, max: 9, step: 1 }
export const HOVER_DELAY: Range = { min: 100, max: 2000, step: 100 }

export const PR_STALE: Range = { min: 1, max: 365, step: 5 }
// 0 turns the polling off.
export const PR_REFRESH: Range = { min: 0, max: 1440, step: 1 }

export function clampTo(range: Range, value: number): number {
  return Math.min(range.max, Math.max(range.min, Math.round(value)))
}

export function stepBy(range: Range, value: number, direction: 1 | -1): number {
  return clampTo(range, value + direction * range.step)
}
