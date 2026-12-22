import type { PullRequest } from '../model/pull-request.ts'
import { isExcluded } from '../repos/repo-pattern.ts'
import { mapWithLimit } from './concurrency.ts'
import { GitHubError } from './errors.ts'
import type { GraphqlClient } from './graphql-client.ts'
import { asArray, asRecord, asString } from './json.ts'
import { mapSearchNode } from './pull-request-mapper.ts'
import { buildSearchJobs, SEARCH_DOCUMENT } from './search-queries.ts'
import type { SearchKind, SearchScope } from './search-queries.ts'

export interface FetchScope extends SearchScope {
  excludePatterns: readonly string[]
}

export interface FetchResult {
  mine: PullRequest[]
  review: PullRequest[]
  warnings: string[]
  samlBlocked: boolean
}

interface Problems {
  warnings: Set<string>
  samlBlocked: boolean
}

const CONCURRENCY = 4
const MAX_PAGES = 10

async function searchAllPages(client: GraphqlClient, query: string, problems: Problems): Promise<PullRequest[]> {
  const found: PullRequest[] = []
  let after: string | null = null
  for (let page = 0; page < MAX_PAGES; page += 1) {
    const response = await client.request(SEARCH_DOCUMENT, { q: query, after })
    response.warnings.forEach((warning) => problems.warnings.add(warning))
    if (response.samlBlocked) problems.samlBlocked = true

    const search = asRecord(response.data.search)
    if (!search) throw new GitHubError('Unexpected response: missing search result')
    for (const node of asArray(search.nodes)) {
      const pr = mapSearchNode(node)
      if (pr) found.push(pr)
    }

    const pageInfo = asRecord(search.pageInfo)
    const cursor = asString(pageInfo?.endCursor)
    if (pageInfo?.hasNextPage !== true || !cursor) break
    after = cursor
  }
  return found
}

function uniqueByUrl(prs: readonly PullRequest[]): PullRequest[] {
  return [...new Map(prs.map((pr) => [pr.url, pr])).values()]
}

export async function fetchPullRequests(client: GraphqlClient, scope: FetchScope): Promise<FetchResult> {
  const jobs = buildSearchJobs(scope)
  const problems: Problems = { warnings: new Set<string>(), samlBlocked: false }
  const results = await mapWithLimit(jobs, CONCURRENCY, (job) => searchAllPages(client, job.query, problems))

  const collect = (kind: SearchKind): PullRequest[] =>
    uniqueByUrl(jobs.flatMap((job, index) => (job.kind === kind ? (results[index] ?? []) : []))).filter(
      (pr) => !isExcluded(pr.repo, scope.excludePatterns),
    )

  return { mine: collect('mine'), review: collect('review'), warnings: [...problems.warnings], samlBlocked: problems.samlBlocked }
}
