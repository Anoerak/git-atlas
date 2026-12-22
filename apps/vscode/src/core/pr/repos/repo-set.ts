import { isExcluded } from './repo-pattern.ts'

export type RepoOrigin = 'explicit' | 'detected'

export interface RepoEntry {
  slug: string
  origins: RepoOrigin[]
  // Every spelling the repository was given under, which differs from slug after a rename.
  names: string[]
}

export interface RepoSet {
  repos: RepoEntry[]
  excluded: string[]
  invalid: string[]
}

export interface RepoSetInput {
  explicit: readonly string[]
  detected: readonly string[]
  excludePatterns: readonly string[]
}

const SLUG = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/

export function isValidSlug(value: string): boolean {
  return SLUG.test(value)
}

function compareSlugs(left: RepoEntry, right: RepoEntry): number {
  return left.slug.localeCompare(right.slug, undefined, { sensitivity: 'base' })
}

function addUnique<T>(list: T[], values: readonly T[]): void {
  for (const value of values) if (!list.includes(value)) list.push(value)
}

function mergeEntry(
  byKey: Map<string, RepoEntry>,
  slug: string,
  origins: readonly RepoOrigin[],
  names: readonly string[],
): void {
  const key = slug.toLowerCase()
  const entry = byKey.get(key) ?? { slug, origins: [], names: [] }
  addUnique(entry.origins, origins)
  addUnique(entry.names, names)
  byKey.set(key, entry)
}

function applyExclusions(
  byKey: ReadonlyMap<string, RepoEntry>,
  patterns: readonly string[],
): Pick<RepoSet, 'repos' | 'excluded'> {
  const excluded: string[] = []
  const repos: RepoEntry[] = []
  for (const entry of byKey.values()) {
    if (isExcluded(entry.slug, patterns)) excluded.push(entry.slug)
    else repos.push(entry)
  }
  return { repos: repos.sort(compareSlugs), excluded }
}

export function buildRepoSet(input: RepoSetInput): RepoSet {
  const byKey = new Map<string, RepoEntry>()
  const invalid: string[] = []

  const add = (slug: string, origin: RepoOrigin): void => {
    if (isValidSlug(slug)) mergeEntry(byKey, slug, [origin], [slug])
    else invalid.push(slug)
  }
  input.explicit.forEach((slug) => add(slug, 'explicit'))
  input.detected.forEach((slug) => add(slug, 'detected'))

  return { ...applyExclusions(byKey, input.excludePatterns), invalid }
}

// Replaces each slug with its canonical name (keys are lower-case given slugs), merges
// entries that turn out to be the same repository and applies the exclusions again.
export function canonicalizeRepoSet(
  set: RepoSet,
  canonicalNames: ReadonlyMap<string, string>,
  excludePatterns: readonly string[],
): RepoSet {
  const byKey = new Map<string, RepoEntry>()
  for (const entry of set.repos) {
    const slug = canonicalNames.get(entry.slug.toLowerCase()) ?? entry.slug
    mergeEntry(byKey, slug, entry.origins, entry.names)
  }
  const { repos, excluded } = applyExclusions(byKey, excludePatterns)
  return { repos, excluded: [...set.excluded, ...excluded], invalid: set.invalid }
}
