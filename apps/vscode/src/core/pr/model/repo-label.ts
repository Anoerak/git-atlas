function shortName(repo: string): string {
  return repo.split('/').pop() ?? repo
}

// The short repository name, or owner/name for the repositories whose short names collide.
export function repoLabels(repos: Iterable<string>): Map<string, string> {
  const unique = [...new Set(repos)]
  const count = new Map<string, number>()
  for (const repo of unique) {
    const key = shortName(repo).toLowerCase()
    count.set(key, (count.get(key) ?? 0) + 1)
  }
  return new Map(unique.map((repo) => [repo, (count.get(shortName(repo).toLowerCase()) ?? 0) > 1 ? repo : shortName(repo)]))
}
