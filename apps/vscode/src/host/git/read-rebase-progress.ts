import { access, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import type { RebaseProgress } from '../../core/model/rebase.ts'
import type { GitRunner } from './git-runner.ts'

const SHORT = 7
const exists = (path: string) => access(path).then(() => true, () => false)
const read = (path: string) => readFile(path, 'utf8').then((text) => text.trim(), () => '')

async function ontoLabel(git: GitRunner, hash: string): Promise<string> {
  const names = (await git.probe(['for-each-ref', '--points-at', hash, '--format=%(refname:short)', 'refs/heads', 'refs/remotes']))?.split('\n').filter(Boolean)
  return names?.[0] ?? hash.slice(0, SHORT)
}

// Where a rebase that stopped stands, from the files git keeps in the repository while it runs.
export async function readRebaseProgress(git: GitRunner, conflicted: number): Promise<RebaseProgress | null> {
  const gitDir = (await git.probe(['rev-parse', '--absolute-git-dir']))?.trim()
  if (!gitDir) return null
  const merge = join(gitDir, 'rebase-merge')
  const apply = join(gitDir, 'rebase-apply')
  const dir = (await exists(merge)) ? merge : (await exists(apply)) ? apply : null
  if (!dir) return null

  const isMerge = dir === merge
  const [step, total, head, onto, stopped, done] = await Promise.all([
    read(join(dir, isMerge ? 'msgnum' : 'next')),
    read(join(dir, isMerge ? 'end' : 'last')),
    read(join(dir, 'head-name')),
    read(join(dir, 'onto')),
    isMerge ? read(join(dir, 'stopped-sha')) : Promise.resolve(''),
    isMerge ? read(join(dir, 'done')) : Promise.resolve(''),
  ])
  const lastCommand = done.split('\n').at(-1)?.trim().split(' ')[0] ?? ''
  const subject = stopped ? (await git.probe(['log', '-1', '--format=%s', stopped, '--']))?.trim() ?? '' : ''
  return {
    step: Number(step) || 0,
    total: Number(total) || 0,
    branch: head.replace(/^refs\/heads\//, '') || null,
    onto: onto ? await ontoLabel(git, onto) : '',
    stoppedHash: stopped || null,
    stoppedSubject: subject,
    reason: conflicted > 0 ? 'conflict' : lastCommand === 'edit' || lastCommand === 'e' ? 'edit' : 'failed',
    autostash: await exists(join(dir, 'autostash')),
  }
}
