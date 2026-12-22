import { shortName } from '../format/name.ts'
import type { CommitWithBody } from '../model/commit.ts'
import { shortHash } from '../model/commit.ts'
import type { NotesData, NotesOptions, NotesResult } from '../model/notes.ts'
import { splitByPullRequest } from './pull-requests.ts'

const OTHER_TITLE = 'Other changes'

function line(commit: CommitWithBody, options: NotesOptions, withAuthor: boolean): string[] {
  const details = [options.hash ? `\`${shortHash(commit.hash)}\`` : '', withAuthor ? shortName(commit.authorName) : ''].filter(Boolean)
  const text = `- ${commit.subject}${details.length > 0 ? ` (${details.join(', ')})` : ''}`
  if (!options.body || commit.body === '') return [text]
  return [text, ...commit.body.split('\n').filter((row) => row.trim() !== '').map((row) => `  ${row.trim()}`)]
}

function section(title: string, commits: CommitWithBody[], options: NotesOptions, withAuthor: boolean): string[] {
  return ['', `### ${title}`, '', ...commits.flatMap((commit) => line(commit, options, withAuthor))]
}

function byAuthor(commits: CommitWithBody[]): Map<string, CommitWithBody[]> {
  const groups = new Map<string, CommitWithBody[]>()
  for (const commit of commits) groups.set(commit.authorName, [...(groups.get(commit.authorName) ?? []), commit])
  return groups
}

// Markdown for a range of commits. Merge commits only ever act as headings, never as lines.
export function buildReleaseNotes(data: NotesData, options: NotesOptions): NotesResult {
  const changes = data.commits.filter((commit) => commit.parents.length < 2)
  const out = [`## ${data.from}...${data.to}`]
  let pullRequests = 0
  if (options.group === 'pull-request') {
    const { groups, other } = splitByPullRequest(data.commits)
    pullRequests = groups.length
    for (const group of groups) out.push(...section(group.number ? `${group.title} (#${group.number})` : group.title, group.commits, options, options.author))
    if (other.length > 0) out.push(...section(groups.length > 0 ? OTHER_TITLE : 'Changes', other, options, options.author))
  } else if (options.group === 'author') {
    for (const [name, commits] of byAuthor(changes)) out.push(...section(name, commits, options, false))
  } else if (changes.length > 0) out.push('', ...changes.flatMap((commit) => line(commit, options, options.author)))
  return {
    markdown: `${out.join('\n')}\n`,
    lines: out.length,
    summary: { commits: data.commits.length, changes: changes.length, pullRequests, authors: new Set(changes.map((commit) => commit.authorName)).size },
  }
}
