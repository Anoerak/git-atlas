import { graphqlEndpoint } from '../../core/pr/github/endpoints.ts'
import { SamlError } from '../../core/pr/github/errors.ts'
import { fetchPullRequests } from '../../core/pr/github/fetch-pull-requests.ts'
import { createGraphqlClient } from '../../core/pr/github/graphql-client.ts'
import type { Snapshot } from '../../core/pr/model/snapshot.ts'
import { buildFetchKey } from '../../core/pr/repos/fetch-key.ts'
import type { RepoSet } from '../../core/pr/repos/repo-set.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import { getGithubSession } from './auth.ts'
import { canonicalizeRepos } from './canonical-repos.ts'
import type { LocalRepo } from './local-repos.ts'
import type { LogFn } from './log.ts'
import { resolveRepos } from './repo-source.ts'
import { readHost, readPrSettings } from './settings-source.ts'

interface OutcomeBase {
  host: string
  repoSet: RepoSet
  localRepos: LocalRepo[]
}

export type RefreshOutcome =
  | (OutcomeBase & { kind: 'noRepos' })
  | (OutcomeBase & { kind: 'signedOut' })
  | (OutcomeBase & { kind: 'fetched'; snapshot: Snapshot; warnings: string[]; samlBlocked: boolean; key: string })
  | (OutcomeBase & { kind: 'failed'; error: unknown })
  | { kind: 'unchanged' }

// What the last successful fetch asked for and when. A refresh that would ask the same is skipped while it is recent.
export interface FetchStamp {
  key: string
  at: number
}

const UNCHANGED_WINDOW_MS = 5 * 60_000

export async function runRefresh(registry: RepoRegistry, log: LogFn, skipIfSameAs?: FetchStamp): Promise<RefreshOutcome> {
  const settings = readPrSettings()
  const host = readHost(settings)
  const resolved = await resolveRepos(registry, settings, host, log)
  const base: OutcomeBase = { host, ...resolved }

  if (resolved.repoSet.repos.length === 0 && settings.orgs.length === 0) return { ...base, kind: 'noRepos' }

  const key = buildFetchKey(host, resolved.repoSet.repos.map((repo) => repo.slug), settings.orgs, settings.excludeRepos)
  if (skipIfSameAs && skipIfSameAs.key === key && Date.now() - skipIfSameAs.at < UNCHANGED_WINDOW_MS) return { kind: 'unchanged' }

  try {
    const session = await getGithubSession(host, 'silent')
    if (!session) return { ...base, kind: 'signedOut' }

    const client = createGraphqlClient({ endpoint: graphqlEndpoint(host), getToken: async () => session.accessToken, onRetry: log })
    const canonical = await canonicalizeRepos(client, resolved, settings.excludeRepos, log)
    const result = await fetchPullRequests(client, { repos: canonical.repoSet.repos.map((repo) => repo.slug), orgs: settings.orgs, excludePatterns: settings.excludeRepos })
    const found = result.mine.length + result.review.length
    if (result.samlBlocked && found === 0) throw new SamlError('GitHub refused the token because of SAML single sign-on')
    const snapshot: Snapshot = { fetchedAt: new Date().toISOString(), host, mine: result.mine, review: result.review }
    return { host, ...canonical, kind: 'fetched', snapshot, warnings: result.warnings, samlBlocked: result.samlBlocked, key }
  } catch (error) {
    return { ...base, kind: 'failed', error }
  }
}
