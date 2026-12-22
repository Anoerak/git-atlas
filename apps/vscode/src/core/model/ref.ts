export type RefKind = 'branch' | 'remote' | 'tag'

export interface RefRecord {
  fullName: string
  name: string
  kind: RefKind
  hash: string
  current: boolean
  upstream: string | null
  ahead: number
  behind: number
  // Local branch whose commits are all reachable from HEAD.
  merged: boolean
  remote: string | null
}

export interface StashRecord {
  ref: string
  hash: string
  base: string
  message: string
  time: number
}

export type BadgeKind = 'head' | 'local' | 'remote' | 'tag' | 'stash'

export interface RefBadge {
  label: string
  kind: BadgeKind
  both: boolean
  remote: string | null
}

export interface RefsData {
  branches: RefRecord[]
  remotes: RefRecord[]
  remoteNames: string[]
  tags: RefRecord[]
  stashes: StashRecord[]
  head: { name: string | null; hash: string | null }
}
