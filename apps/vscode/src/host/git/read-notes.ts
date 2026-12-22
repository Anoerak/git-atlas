import { BODY_FORMAT, parseLogWithBody } from '../../core/git/parse-log.ts'
import type { NotesData } from '../../core/model/notes.ts'
import { NOTES_LIMIT } from '../../core/model/notes.ts'
import type { GitRunner } from './git-runner.ts'

// The commits that `to` has and `from` does not, newest first, with their bodies for pull request titles.
export async function readNotes(git: GitRunner, from: string, to: string): Promise<NotesData> {
  const output = await git.run(['log', '-z', '--no-color', '--date-order', `--max-count=${NOTES_LIMIT + 1}`, `--format=${BODY_FORMAT}`, `${from}..${to}`, '--'])
  const all = parseLogWithBody(output)
  return { from, to, commits: all.slice(0, NOTES_LIMIT), truncated: all.length > NOTES_LIMIT }
}
