import type { PullRequest } from './pull-request.ts'

export interface Snapshot {
  fetchedAt: string
  host: string
  mine: PullRequest[]
  review: PullRequest[]
}

export interface Notice {
  level: 'info' | 'warning' | 'error'
  text: string
  // Set when the notice has a dedicated remedy the UI offers (see `gitAtlas.signInAgain`).
  code?: 'saml'
}
