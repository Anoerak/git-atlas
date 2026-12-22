import type { CommitWithBody } from './commit.ts'

export type NotesGroup = 'pull-request' | 'author' | 'none'

export interface NotesOptions {
  group: NotesGroup
  hash: boolean
  author: boolean
  body: boolean
}

// The commits between two refs, newest first, as git log from..to lists them.
export interface NotesData {
  from: string
  to: string
  commits: CommitWithBody[]
  truncated: boolean
}

export interface NotesSummary {
  commits: number
  changes: number
  pullRequests: number
  authors: number
}

export interface NotesResult {
  markdown: string
  lines: number
  summary: NotesSummary
}

export const NOTES_LIMIT = 2000
