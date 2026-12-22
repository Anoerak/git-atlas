import type { CommitDetail, CommitRecord, CommitWithBody } from '../model/commit.ts'

const FIELD = '\x1f'

export const LOG_FORMAT = ['%H', '%P', '%an', '%ae', '%at', '%s'].join('%x1f')
export const BODY_FORMAT = ['%H', '%P', '%an', '%ae', '%at', '%s', '%b'].join('%x1f')
export const DETAIL_FORMAT = ['%H', '%P', '%an', '%ae', '%at', '%s', '%cn', '%ct', '%b'].join('%x1f')

function splitParents(field: string): string[] {
  return field === '' ? [] : field.split(' ')
}

function toRecord(fields: string[]): CommitRecord | null {
  const [hash, parents, authorName, authorEmail, authorTime, subject] = fields
  if (!hash || parents === undefined) return null
  return { hash, parents: splitParents(parents), authorName: authorName ?? '', authorEmail: authorEmail ?? '', authorTime: Number(authorTime) || 0, subject: subject ?? '' }
}

export function parseLog(output: string): CommitRecord[] {
  const commits: CommitRecord[] = []
  for (const record of output.split('\0')) {
    if (record.trim() === '') continue
    const commit = toRecord(record.replace(/^\n/, '').split(FIELD))
    if (commit) commits.push(commit)
  }
  return commits
}

export function parseLogWithBody(output: string): CommitWithBody[] {
  const commits: CommitWithBody[] = []
  for (const record of output.split('\0')) {
    if (record.trim() === '') continue
    const fields = record.replace(/^\n/, '').split(FIELD)
    const base = toRecord(fields)
    if (base) commits.push({ ...base, body: fields.slice(6).join(FIELD).trim() })
  }
  return commits
}

export function parseDetail(output: string): CommitDetail | null {
  const fields = output.replace(/\0$/, '').split(FIELD)
  const base = toRecord(fields)
  if (!base) return null
  const [, , , , , , committerName, committerTime, ...body] = fields
  return { ...base, committerName: committerName ?? '', committerTime: Number(committerTime) || 0, body: body.join(FIELD).trim() }
}
