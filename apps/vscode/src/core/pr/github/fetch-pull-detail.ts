import type { PullConversation } from '../model/pull-conversation.ts'
import type { ChangedFile, FileStatus, PullDetail } from '../model/pull-detail.ts'
import type { GraphqlClient } from './graphql-client.ts'
import { asArray, asNumber, asRecord, asString } from './json.ts'
import type { JsonRecord } from './json.ts'
import { mapChangedFiles, mapPullConversation, mapPullDetail } from './pull-detail-mapper.ts'
import { CONVERSATION_QUERY, DETAIL_QUERY, MORE_FILES_QUERY } from './pull-detail-queries.ts'
import type { RestClient } from './rest-client.ts'

// A hundred files a page; a pull request with more is read page by page up to this many pages.
const MAX_FILE_PAGES = 5
// The patches come from the REST endpoint, a hundred files a page too; GitHub itself stops at 3000 files.
const MAX_PATCH_PAGES = 10

function variablesFor(repo: string, number: number): JsonRecord | undefined {
  const [owner, name, ...rest] = repo.split('/')
  return owner && name && rest.length === 0 ? { owner, name, number } : undefined
}

const pullRequestOf = (data: JsonRecord): unknown => asRecord(asRecord(data.repository)?.pullRequest)

export async function fetchPullDetail(client: GraphqlClient, repo: string, number: number): Promise<PullDetail | undefined> {
  const variables = variablesFor(repo, number)
  if (!variables) return undefined
  const node = pullRequestOf((await client.request(DETAIL_QUERY, variables)).data)
  const detail = mapPullDetail(node, repo)
  if (!detail) return undefined

  let page = asRecord(asRecord(asRecord(node)?.files)?.pageInfo)
  for (let pages = 1; page?.hasNextPage === true && pages < MAX_FILE_PAGES; pages += 1) {
    const after = asString(page.endCursor)
    if (!after) break
    try {
      const more = asRecord(asRecord(pullRequestOf((await client.request(MORE_FILES_QUERY, { ...variables, after })).data))?.files)
      detail.files.push(...mapChangedFiles(more))
      page = asRecord(more?.pageInfo)
    } catch {
      // The first page arrived, so a later page that fails leaves a shorter list; `changedFiles` still says how many there are.
      break
    }
  }
  return detail
}

export async function fetchPullConversation(client: GraphqlClient, repo: string, number: number): Promise<PullConversation | undefined> {
  const variables = variablesFor(repo, number)
  if (!variables) return undefined
  return mapPullConversation(pullRequestOf((await client.request(CONVERSATION_QUERY, variables)).data), repo)
}

// A file of the pull request with the patch GitHub gives for it. GitHub leaves `patch` out for a binary file and for one that is too large.
export interface FilePatch extends ChangedFile {
  oldPath: string | undefined
  patch: string | undefined
}

const REST_STATUS: Record<string, FileStatus> = { added: 'A', removed: 'D', renamed: 'R', copied: 'C', changed: 'T' }

export function mapFilePatch(node: unknown): FilePatch | undefined {
  const file = asRecord(node)
  const path = asString(file?.filename)
  if (!file || !path) return undefined
  return {
    path,
    oldPath: asString(file.previous_filename),
    status: REST_STATUS[asString(file.status) ?? ''] ?? 'M',
    additions: asNumber(file.additions) ?? 0,
    deletions: asNumber(file.deletions) ?? 0,
    patch: asString(file.patch),
  }
}

export async function fetchFilePatches(client: RestClient, repo: string, number: number): Promise<FilePatch[]> {
  const parts = repo.split('/')
  if (parts.length !== 2 || parts.some((part) => part === '')) return []
  const [owner, name] = parts.map(encodeURIComponent)
  const files: FilePatch[] = []
  let url: string | undefined = client.resolve(`/repos/${owner}/${name}/pulls/${number}/files?per_page=100`)
  for (let page = 0; url && page < MAX_PATCH_PAGES; page += 1) {
    const result = await client.get(url)
    files.push(...asArray(result.body).map(mapFilePatch).filter((file): file is FilePatch => file !== undefined))
    url = result.next
  }
  return files
}
