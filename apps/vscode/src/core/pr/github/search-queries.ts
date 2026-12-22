export const REPOS_PER_QUERY = 5

export type SearchKind = 'mine' | 'review'

export interface SearchJob {
  kind: SearchKind
  query: string
}

export interface SearchScope {
  repos: readonly string[]
  orgs: readonly string[]
}

export const SEARCH_DOCUMENT = `
query ($q: String!, $after: String) {
  search(type: ISSUE, query: $q, first: 100, after: $after) {
    pageInfo { hasNextPage endCursor }
    nodes {
      __typename
      ... on PullRequest {
        number title url isDraft createdAt updatedAt reviewDecision headRefName mergeable isCrossRepository
        author { __typename login }
        labels(first: 5) { nodes { name } }
        repository { nameWithOwner }
        reviewRequests(first: 1) { totalCount }
        commits(last: 1) {
          nodes {
            commit {
              statusCheckRollup {
                state
                contexts(first: 1) {
                  checkRunCountsByState { state count }
                  statusContextCountsByState { state count }
                }
              }
            }
          }
        }
      }
    }
  }
}`

export function chunk<T>(items: readonly T[], size: number): T[][] {
  const chunks: T[][] = []
  for (let start = 0; start < items.length; start += size) chunks.push(items.slice(start, start + size))
  return chunks
}

// Several repo: qualifiers are OR-ed by GitHub, so each chunk covers up to REPOS_PER_QUERY repos.
// Organizations get one query each, because mixing repo: and org: qualifiers would AND them.
export function buildScopeQualifiers(scope: SearchScope): string[] {
  const repoChunks = chunk(scope.repos, REPOS_PER_QUERY).map((repos) => repos.map((repo) => `repo:${repo}`).join(' '))
  const orgQueries = scope.orgs.map((org) => `org:${org} archived:false`)
  return [...repoChunks, ...orgQueries]
}

export function buildSearchJobs(scope: SearchScope): SearchJob[] {
  return buildScopeQualifiers(scope).flatMap((qualifiers) => [
    { kind: 'mine' as const, query: `is:pr is:open sort:updated-desc author:@me ${qualifiers}` },
    { kind: 'review' as const, query: `is:pr is:open -is:draft sort:updated-desc review-requested:@me ${qualifiers}` },
  ])
}
