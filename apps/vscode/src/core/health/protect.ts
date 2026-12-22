const MAIN_NAMES = /^(main|master|develop|development|dev|trunk|stable|production|prod|staging)$/

export interface ProtectInput {
  // The branch name without its remote.
  name: string
  current: boolean
  otherWorktree: boolean
  baseName: string | null
}

// Branches that Git Atlas will not delete from the health dialog.
export function protectedReason({ name, current, otherWorktree, baseName }: ProtectInput): string | null {
  if (current) return 'Checked out here'
  if (otherWorktree) return 'Checked out in another worktree'
  if (name === baseName || MAIN_NAMES.test(name)) return 'Main branch'
  if (name.startsWith('release/')) return 'Release branch'
  return null
}
