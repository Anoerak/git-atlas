import { resolveCanonicalNames } from '../../core/pr/github/canonical-names.ts'
import { GitHubError } from '../../core/pr/github/errors.ts'
import type { GraphqlClient } from '../../core/pr/github/graphql-client.ts'
import { canonicalizeRepoSet } from '../../core/pr/repos/repo-set.ts'
import type { LogFn } from './log.ts'
import type { ResolvedRepos } from './repo-source.ts'

// A clone's remote can still carry an old repository name. GitHub search does not follow renames,
// so the queried names, the repository list and the checkout matching all use the canonical ones.
export async function canonicalizeRepos(
  client: GraphqlClient,
  resolved: ResolvedRepos,
  excludePatterns: readonly string[],
  log: LogFn,
): Promise<ResolvedRepos> {
  try {
    const names = await resolveCanonicalNames(client, resolved.repoSet.repos.map((entry) => entry.slug))
    for (const entry of resolved.repoSet.repos) {
      const canonical = names.get(entry.slug.toLowerCase())
      if (canonical && canonical.toLowerCase() !== entry.slug.toLowerCase()) log(`${entry.slug} is now ${canonical}`)
    }
    return {
      repoSet: canonicalizeRepoSet(resolved.repoSet, names, excludePatterns),
      localRepos: resolved.localRepos.map((repo) => ({ ...repo, slug: names.get(repo.slug.toLowerCase()) ?? repo.slug })),
    }
  } catch (error) {
    if (!(error instanceof GitHubError)) throw error
    log(`Repository names were not resolved, using them as given: ${error.message}`)
    return resolved
  }
}
