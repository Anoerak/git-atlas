import type { FileChange } from '../../core/model/status.ts'
import { discardTarget } from '../../core/protocol/discard-target.ts'
import { openDiff } from '../app/open-diff.ts'
import { perform } from '../app/perform.ts'
import type { FileAction } from './file-list.ts'

// What the buttons of the Changes groups do, for one file and for a whole folder.
export type Group = 'staged' | 'changed' | 'untracked' | 'conflicted'

export const GROUP_ACTIONS: Record<Group, FileAction[]> = {
  staged: ['open', 'unstage'],
  changed: ['open', 'discard', 'stage'],
  untracked: ['open', 'discard', 'stage'],
  conflicted: ['open'],
}

export const paths = (files: FileChange[]): string[] => files.flatMap((file) => [file.path, ...(file.oldPath && file.status === 'R' ? [file.oldPath] : [])])

export async function runFileAction(group: Group, file: FileChange, action: FileAction): Promise<void> {
  if (action === 'open') await perform({ kind: 'openFile', path: file.path })
  else if (action === 'stage') await perform({ kind: 'stage', paths: [file.path] })
  else if (action === 'unstage') await perform({ kind: 'unstage', paths: paths([file]) })
  else await perform({ kind: 'discard', files: [discardTarget(file, group === 'untracked')] })
}

// A folder's buttons act on every file below it.
export async function runDirAction(group: Group, files: FileChange[], action: FileAction): Promise<void> {
  if (action === 'stage') await perform({ kind: 'stage', paths: paths(files) })
  else if (action === 'unstage') await perform({ kind: 'unstage', paths: paths(files) })
  else if (action === 'discard') await perform({ kind: 'discard', files: files.map((file) => discardTarget(file, group === 'untracked')) })
}

export function openFileDiff(group: Group, file: FileChange): void {
  if (group === 'conflicted') void perform({ kind: 'openFile', path: file.path })
  else openDiff({ type: group === 'staged' ? 'staged' : 'unstaged', file })
}
