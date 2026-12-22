export type MoveKind = 'same' | 'forward' | 'back' | 'diverged'

export interface PlanCommit {
  hash: string
  subject: string
}

// What moving a branch to another commit would do.
export interface MovePlan {
  branch: string
  current: boolean
  from: string
  to: string
  subject: string
  kind: MoveKind
  adds: PlanCommit[]
  addCount: number
  leaves: PlanCommit[]
  leaveCount: number
  upstream: { name: string; hash: string } | null
  uncommitted: number
}

export const PLAN_LIST_LENGTH = 4
