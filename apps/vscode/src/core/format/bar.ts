export type BarBlock = 'add' | 'del'

export const BAR_BLOCKS = 5

// Five blocks showing the share of added and deleted lines, as in GitHub's file list.
export function changeBar(additions: number, deletions: number): BarBlock[] {
  const total = additions + deletions
  const added = total === 0 ? 0 : Math.round((additions / total) * BAR_BLOCKS)
  return Array.from({ length: BAR_BLOCKS }, (_, index) => (index < added || deletions === 0 ? 'add' : 'del'))
}
