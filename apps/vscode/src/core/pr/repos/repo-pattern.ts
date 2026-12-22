function escapeRegExp(text: string): string {
  return text.replace(/[.+?^${}()|[\]\\]/g, '\\$&')
}

// `*` matches within one path segment, so `acme/*` never crosses the slash.
function patternToRegExp(pattern: string): RegExp {
  const source = pattern.split('*').map(escapeRegExp).join('[^/]*')
  return new RegExp(`^${source}$`, 'i')
}

export function matchesRepoPattern(slug: string, pattern: string): boolean {
  return patternToRegExp(pattern.trim()).test(slug)
}

export function isExcluded(slug: string, patterns: readonly string[]): boolean {
  return patterns.some((pattern) => matchesRepoPattern(slug, pattern))
}
