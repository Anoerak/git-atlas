import type { MergePreviewData } from '../model/merge.ts'

export type RichPart = string | { bold: string }

const plural = (count: number, one: string, many = `${one}s`): string => `${count} ${count === 1 ? one : many}`

// "4 commits come in · 5 files change"; the line counts are drawn separately in colour.
export function incomingSummary(preview: MergePreviewData): string {
  if (preview.incomingCount === 0) return 'Already up to date. Nothing to merge.'
  const commits = `${plural(preview.incomingCount, 'commit')} ${preview.incomingCount === 1 ? 'comes' : 'come'} in`
  return `${commits} · ${plural(preview.files, 'file')} ${preview.files === 1 ? 'changes' : 'change'}`
}

export function conflictTitle(count: number): string {
  return `${plural(count, 'file')} would conflict`
}

export function confirmLabel(preview: MergePreviewData | null): string {
  const count = preview?.conflicts.length ?? 0
  return count > 0 ? `Merge, then resolve ${plural(count, 'conflict')}` : 'Merge'
}

// Says whether the uncommitted changes sit in files that the merge also changes.
export function overlapText(preview: MergePreviewData): string {
  const { uncommitted, overlap } = preview
  if (overlap.length === 0) return `Your ${plural(uncommitted, 'uncommitted change')} ${uncommitted === 1 ? 'does' : 'do'} not overlap with this merge`
  return `${overlap.length} of your ${plural(uncommitted, 'uncommitted change')} ${overlap.length === 1 ? 'is' : 'are'} in files this merge also changes`
}

// A merge commit cannot start while anything is staged, even in unrelated files; a fast-forward only minds the files it changes.
export function stagedBlock(preview: MergePreviewData, mode: 'ff' | 'no-ff'): string | null {
  const count = preview.staged.length
  const makesCommit = !preview.fastForward || mode === 'no-ff'
  if (!makesCommit || count === 0 || preview.incomingCount === 0 || preview.error) return null
  return `${plural(count, 'staged change')} ${count === 1 ? 'blocks' : 'block'} a merge commit. Commit, stash or unstage ${count === 1 ? 'it' : 'them'} first.`
}

export function fastForwardHint(preview: MergePreviewData | null): string {
  if (!preview) return 'git merge'
  return preview.fastForward ? 'The branch can fast-forward, so no merge commit is created.' : 'Both branches have new commits, so a merge commit is created anyway.'
}

// The text of the banner in Compare, which looks at the merge of the compared branch into the base.
export function bannerText(preview: MergePreviewData): { tone: 'warn' | 'ok'; title: string; text: RichPart[] } | null {
  const { base, target } = preview
  if (preview.error) return { tone: 'warn', title: 'Cannot be merged', text: [preview.error] }
  if (!preview.supported || preview.incomingCount === 0) return null
  const checked = ' Checked with git merge-tree, nothing was changed.'
  if (preview.conflicts.length > 0) {
    return { tone: 'warn', title: `Would conflict in ${plural(preview.conflicts.length, 'file')}`, text: ['Merging ', { bold: target }, ' into ', { bold: base }, ` would stop on conflicts.${checked}`] }
  }
  const size = `${plural(preview.incomingCount, 'commit')}, ${plural(preview.files, 'file')}`
  return { tone: 'ok', title: 'Merges cleanly', text: ['Merging ', { bold: target }, ' into ', { bold: base }, ` has no conflicts: ${size}.${checked}`] }
}
