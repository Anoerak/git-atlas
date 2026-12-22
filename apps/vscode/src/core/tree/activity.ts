import { ACTIVITY_DAYS, ACTIVITY_STEP_DAYS } from '../model/tree.ts'

const DAY = 86_400

// Commits per two-day step over the last 14 days, oldest first.
export function bucketActivity(times: number[], nowSeconds: number): number[] {
  const steps = Math.ceil(ACTIVITY_DAYS / ACTIVITY_STEP_DAYS)
  const counts = Array.from({ length: steps }, () => 0)
  for (const time of times) {
    const age = Math.floor((nowSeconds - time) / (DAY * ACTIVITY_STEP_DAYS))
    if (age >= 0 && age < steps) counts[steps - 1 - age]! += 1
  }
  return counts
}
