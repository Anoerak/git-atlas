import { mapWithLimit } from './concurrency.ts'
import type { GraphqlClient } from './graphql-client.ts'
import { asRecord, asString } from './json.ts'
import { chunk } from './search-queries.ts'

const REPOS_PER_LOOKUP = 25
const CONCURRENCY = 4

// One aliased lookup per repository. GitHub's repository() follows renames, search does not.
export function buildResolveDocument(count: number): string {
  const indexes = Array.from({ length: count }, (_, index) => index)
  const variables = indexes.map((index) => `$o${index}: String!, $n${index}: String!`).join(', ')
  const fields = indexes.map((index) => `r${index}: repository(owner: $o${index}, name: $n${index}) { nameWithOwner }`)
  return `query (${variables}) {\n  ${fields.join('\n  ')}\n}`
}

function splitSlug(slug: string): { owner: string; name: string } {
  const [owner = '', name = ''] = slug.split('/')
  return { owner, name }
}

async function resolveGroup(client: GraphqlClient, slugs: readonly string[]): Promise<[string, string][]> {
  const variables: Record<string, string> = {}
  slugs.forEach((slug, index) => {
    const { owner, name } = splitSlug(slug)
    variables[`o${index}`] = owner
    variables[`n${index}`] = name
  })
  // Unknown or inaccessible repositories come back as null next to a NOT_FOUND warning, which is expected.
  const { data } = await client.request(buildResolveDocument(slugs.length), variables)
  return slugs.flatMap((slug, index): [string, string][] => {
    const canonical = asString(asRecord(data[`r${index}`])?.nameWithOwner)
    return canonical ? [[slug.toLowerCase(), canonical]] : []
  })
}

// Maps each lower-cased slug to its canonical owner/name; repositories that cannot be resolved are absent.
export async function resolveCanonicalNames(client: GraphqlClient, slugs: readonly string[]): Promise<Map<string, string>> {
  const groups = await mapWithLimit(chunk(slugs, REPOS_PER_LOOKUP), CONCURRENCY, (group) => resolveGroup(client, group))
  return new Map(groups.flat())
}
