import type { Settings } from '../../core/pr/model/settings.ts'
import { buildRepoSet } from '../../core/pr/repos/repo-set.ts'
import type { RepoSet } from '../../core/pr/repos/repo-set.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import type { LogFn } from './log.ts'
import { detectLocalRepos } from './local-repos.ts'
import type { LocalRepo } from './local-repos.ts'

export interface ResolvedRepos {
  repoSet: RepoSet
  localRepos: LocalRepo[]
}

// Local repos are always detected because checkout needs them; autoDetect only decides
// whether they also join the set of repositories that are queried.
export async function resolveRepos(registry: RepoRegistry, settings: Settings, host: string, log: LogFn): Promise<ResolvedRepos> {
  const localRepos = await detectLocalRepos(registry, host, settings.autoDetectAllRemotes, log)
  const repoSet = buildRepoSet({
    explicit: settings.repos,
    detected: settings.autoDetect ? localRepos.map((repo) => repo.slug) : [],
    excludePatterns: settings.excludeRepos,
  })
  repoSet.invalid.forEach((entry) => log(`Ignored invalid repository entry "${entry}"`))
  repoSet.excluded.forEach((slug) => log(`Excluded ${slug}`))
  return { repoSet, localRepos }
}
