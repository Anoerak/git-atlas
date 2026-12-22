// Identifies what a fetch asked for, so a refresh that would ask for the same thing can be skipped.
export function buildFetchKey(host: string, slugs: readonly string[], orgs: readonly string[], excludes: readonly string[]): string {
  const normalized = (values: readonly string[]): string[] => values.map((value) => value.toLowerCase()).sort()
  return JSON.stringify([host.toLowerCase(), normalized(slugs), normalized(orgs), normalized(excludes)])
}
