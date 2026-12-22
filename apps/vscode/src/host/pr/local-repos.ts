import * as vscode from 'vscode'
import { parseRemoteUrl } from '../../core/pr/repos/remote-parser.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import type { LogFn } from './log.ts'

export interface LocalRepo {
  slug: string
  // The name as the remote spells it. `slug` becomes the current name once renames are resolved.
  remoteSlug: string
  remote: string
  // The repository in Git Atlas, which is also its folder.
  repoId: string
}

interface RemoteInfo {
  name: string
  url: string
}

// Remote URLs can carry credentials, so logs name the remote and never print its URL.
async function remotesFromGit(registry: RepoRegistry, id: string, log: LogFn): Promise<RemoteInfo[]> {
  if (!vscode.workspace.isTrusted) {
    log(`Skipped ${id}: the workspace is not trusted`)
    return []
  }
  const git = registry.require(id).git
  const names = ((await git.probe(['remote'])) ?? '').split('\n').map((name) => name.trim()).filter(Boolean)
  const found = await Promise.all(names.map(async (name) => ({ name, url: ((await git.probe(['remote', 'get-url', name])) ?? '').trim() })))
  return found.filter((remote) => remote.url !== '')
}

async function remotesOf(registry: RepoRegistry, id: string, log: LogFn): Promise<RemoteInfo[]> {
  const fromApi = registry.require(id).api.state.remotes.flatMap((remote) => {
    const url = remote.fetchUrl ?? remote.pushUrl
    return url ? [{ name: remote.name, url }] : []
  })
  return fromApi.length > 0 ? fromApi : remotesFromGit(registry, id, log)
}

// The repositories Git Atlas has open that are on `host`, which is where checkout, compare and the graph can reach.
export async function detectLocalRepos(registry: RepoRegistry, host: string, allRemotes: boolean, log: LogFn): Promise<LocalRepo[]> {
  const found = new Map<string, LocalRepo>()
  for (const repo of registry.all()) {
    const remotes = (await remotesOf(registry, repo.id, log)).filter((remote) => allRemotes || remote.name === 'origin')
    if (remotes.length === 0) log(`No usable remote in "${repo.name}"`)
    for (const remote of remotes) {
      const ref = parseRemoteUrl(remote.url)
      if (!ref) {
        log(`Skipped "${repo.name}" (${remote.name}): not a GitHub remote`)
      } else if (ref.host !== host) {
        log(`Skipped "${repo.name}" (${remote.name}): host ${ref.host} is not ${host}`)
      } else {
        const slug = `${ref.owner}/${ref.name}`
        if (!found.has(slug.toLowerCase())) found.set(slug.toLowerCase(), { slug, remoteSlug: slug, remote: remote.name, repoId: repo.id })
      }
    }
  }
  return [...found.values()]
}
