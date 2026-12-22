import { NOTES_LIMIT } from '../model/notes.ts'
import type { NotesGroup, NotesSummary } from '../model/notes.ts'

const plural = (count: number, one: string, many = `${one}s`): string => `${count} ${count === 1 ? one : many}`

// The sentences under the options of the release notes dialog.
export function describeNotes(summary: NotesSummary, group: NotesGroup, truncated = false): string[] {
  const lines = describeCounts(summary, group)
  return truncated ? [...lines, `Only the newest ${NOTES_LIMIT} commits are included.`] : lines
}

function describeCounts(summary: NotesSummary, group: NotesGroup): string[] {
  const lead = `${plural(summary.commits, 'commit')} in the range.`
  const by = `by ${plural(summary.authors, 'author')}`
  if (group === 'pull-request') {
    const second = `${plural(summary.changes, 'change')} in ${plural(summary.pullRequests, 'pull request')} ${by}.`
    const heads = summary.pullRequests
    const note = heads === 0 ? '' : ` The ${plural(heads, 'merge commit')} ${heads === 1 ? 'becomes a heading' : 'become headings'}.`
    return [lead, `${second}${note}`]
  }
  return [lead, `${plural(summary.changes, 'change')} ${by}.`]
}
