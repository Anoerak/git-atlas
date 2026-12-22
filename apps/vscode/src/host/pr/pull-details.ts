import { graphqlEndpoint, restEndpoint } from '../../core/pr/github/endpoints.ts'
import { describeFailure } from '../../core/pr/github/failure-notice.ts'
import { fetchFilePatches, fetchPullConversation, fetchPullDetail } from '../../core/pr/github/fetch-pull-detail.ts'
import { createGraphqlClient } from '../../core/pr/github/graphql-client.ts'
import type { GraphqlClient } from '../../core/pr/github/graphql-client.ts'
import { createRestClient } from '../../core/pr/github/rest-client.ts'
import type { RestClient } from '../../core/pr/github/rest-client.ts'
import type { PullPageData, PullParts, PullPatchData } from '../../core/pr/view/pull-data.ts'
import { getGithubSession } from './auth.ts'
import { prLog } from './log.ts'
import { readHost, readPrSettings } from './settings-source.ts'

const SIGN_IN = 'Not signed in to GitHub. Run "Git Atlas: Sign In to GitHub".'

// The reason in plain words: the same text as the lists show, without their warning sign.
function reasonOf(error: unknown): string {
  const text = describeFailure(error, undefined).text.replace(/^⚠️\s*/, '')
  prLog(`Reading a pull request failed: ${text}`)
  return text
}

// One pull request, read when it is selected or opened. Nothing is kept: the page always shows what GitHub says now.
export class PullDetails {
  async page(repo: string, number: number, parts: PullParts): Promise<PullPageData> {
    const empty: PullPageData = { detail: null, conversation: null, detailError: null, conversationError: null }
    const client = await this.graphql()
    if (!client) return { ...empty, detailError: SIGN_IN, conversationError: parts === 'both' ? SIGN_IN : null }
    const [detail, conversation] = await Promise.allSettled([
      fetchPullDetail(client, repo, number),
      parts === 'both' ? fetchPullConversation(client, repo, number) : Promise.resolve(undefined),
    ])
    const missing = 'GitHub did not return this pull request.'
    return {
      detail: detail.status === 'fulfilled' ? (detail.value ?? null) : null,
      detailError: detail.status === 'rejected' ? reasonOf(detail.reason) : detail.value ? null : missing,
      conversation: conversation.status === 'fulfilled' ? (conversation.value ?? null) : null,
      conversationError: parts === 'detail' ? null : conversation.status === 'rejected' ? reasonOf(conversation.reason) : conversation.value ? null : missing,
    }
  }

  async patches(repo: string, number: number): Promise<PullPatchData> {
    const client = await this.rest()
    if (!client) return { files: [], error: SIGN_IN }
    try {
      return { files: await fetchFilePatches(client, repo, number), error: null }
    } catch (error) {
      return { files: [], error: reasonOf(error) }
    }
  }

  private async graphql(): Promise<GraphqlClient | undefined> {
    const host = readHost(readPrSettings())
    const session = await getGithubSession(host, 'silent')
    if (!session) return undefined
    return createGraphqlClient({ endpoint: graphqlEndpoint(host), getToken: async () => session.accessToken, onRetry: prLog })
  }

  private async rest(): Promise<RestClient | undefined> {
    const host = readHost(readPrSettings())
    const session = await getGithubSession(host, 'silent')
    if (!session) return undefined
    return createRestClient({ baseUrl: restEndpoint(host), getToken: async () => session.accessToken })
  }
}
