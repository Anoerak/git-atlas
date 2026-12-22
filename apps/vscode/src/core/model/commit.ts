export interface CommitRecord {
  hash: string
  parents: string[]
  authorName: string
  authorEmail: string
  authorTime: number
  subject: string
}

export interface CommitDetail extends CommitRecord {
  committerName: string
  committerTime: number
  body: string
}

export interface CommitWithBody extends CommitRecord {
  body: string
}

export const SHORT_HASH_LENGTH = 7

export function shortHash(hash: string): string {
  return hash.slice(0, SHORT_HASH_LENGTH)
}
