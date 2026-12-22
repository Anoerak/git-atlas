import { leftOutReason } from '../../core/copilot/left-out.ts'
import type { LeftOutReason } from '../../core/copilot/left-out.ts'
import { RECENT_SUBJECTS, splitPatch } from '../../core/copilot/prompt.ts'
import type { FilePatch } from '../../core/copilot/prompt.ts'
import type { FileChange } from '../../core/model/status.ts'
import { currentBranchOf } from '../git/current-branch.ts'
import type { GitRunner } from '../git/git-runner.ts'
import { emptyTree, readDiffFiles } from '../git/read-diff.ts'

const MAX_PATHS = 300

export interface StagedChanges {
  files: FileChange[]
  // The files whose changes are sent, and the ones that are not, with the reason.
  included: FileChange[]
  leftOut: { file: FileChange; reason: LeftOutReason }[]
  patches: FilePatch[]
  recent: string[]
  branch: string | null
  // The message of the commit being amended; null for a new commit.
  amending: string | null
}

// What goes into the commit: the index against HEAD, or against the parent of HEAD when the last commit is being amended.
async function diffBase(git: GitRunner, amend: boolean): Promise<string[]> {
  if (!amend) return ['--cached']
  const parent = (await git.probe(['rev-parse', '--verify', '-q', 'HEAD^']))?.trim()
  return ['--cached', parent || (await emptyTree(git))]
}

const pathsOf = (files: FileChange[]): string[] => files.flatMap((file) => (file.oldPath ? [file.path, file.oldPath] : [file.path]))

export async function readStagedChanges(git: GitRunner, amend: boolean): Promise<StagedChanges> {
  const base = await diffBase(git, amend)
  const files = await readDiffFiles(git, base)
  const leftOut = files.flatMap((file) => {
    const reason = leftOutReason(file.path)
    return reason ? [{ file, reason }] : []
  })
  const included = files.filter((file) => !leftOut.some((entry) => entry.file === file)).slice(0, MAX_PATHS)
  const [diff, recent, branch, message] = await Promise.all([
    included.length > 0 ? git.run(['--literal-pathspecs', 'diff', '--no-color', '--no-ext-diff', '-M', '-U2', ...base, '--', ...pathsOf(included)]) : Promise.resolve(''),
    git.probe(['log', `--max-count=${RECENT_SUBJECTS}`, '--format=%s']),
    currentBranchOf(git),
    amend ? git.probe(['log', '-1', '--format=%B']) : Promise.resolve(null),
  ])
  return {
    files,
    included,
    leftOut,
    patches: splitPatch(diff),
    recent: (recent ?? '').split('\n').filter(Boolean),
    branch,
    amending: message === null ? null : message.trim(),
  }
}
