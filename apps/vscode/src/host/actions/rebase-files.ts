import { mkdir, rm, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import type { TodoFile } from '../../core/rebase/todo.ts'
import type { GitRunner } from '../git/git-runner.ts'

const FOLDER = 'git-atlas-rebase'

// Inside the git directory, so nothing shows up in the work tree and it goes with the repository.
export async function rebaseFolder(git: GitRunner): Promise<string> {
  const gitDir = (await git.run(['rev-parse', '--absolute-git-dir'])).trim()
  return join(gitDir, FOLDER)
}

export async function removeRebaseFiles(git: GitRunner): Promise<void> {
  await rm(await rebaseFolder(git), { recursive: true, force: true })
}

// The todo and the messages it reads, fresh for this rebase. The rebase can stop and be continued much later, so they stay
// until it ends.
export async function writeRebaseFiles(git: GitRunner, todo: string, messages: TodoFile[], dir: string): Promise<string> {
  await rm(dir, { recursive: true, force: true })
  await mkdir(dir, { recursive: true })
  const path = join(dir, 'todo')
  await writeFile(path, todo)
  for (const file of messages) await writeFile(join(dir, file.name), file.text)
  return path
}
