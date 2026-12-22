import type { RefRecord } from '../model/ref.ts'

const FIELD = '\x1f'
const HEADS = 'refs/heads/'
const REMOTES = 'refs/remotes/'
const TAGS = 'refs/tags/'

export const REFS_FORMAT = ['%(refname)', '%(objectname)', '%(*objectname)', '%(upstream)', '%(HEAD)', '%(upstream:track)'].join('%1f')

export function parseTrack(track: string): { ahead: number; behind: number } {
  const ahead = /ahead (\d+)/.exec(track)
  const behind = /behind (\d+)/.exec(track)
  return { ahead: ahead ? Number(ahead[1]) : 0, behind: behind ? Number(behind[1]) : 0 }
}

export function splitRemote(rest: string, remoteNames: string[]): { remote: string; branch: string } | null {
  const remote = remoteNames.filter((name) => rest.startsWith(`${name}/`)).sort((a, b) => b.length - a.length)[0]
  return remote ? { remote, branch: rest.slice(remote.length + 1) } : null
}

function stripRemotePrefix(upstream: string): string | null {
  return upstream.startsWith(REMOTES) ? upstream.slice(REMOTES.length) : null
}

export function parseRefs(output: string, remoteNames: string[]): RefRecord[] {
  const refs: RefRecord[] = []
  for (const line of output.split('\n')) {
    const [fullName, object, peeled, upstream, head, track] = line.split(FIELD)
    if (!fullName || !object) continue
    const hash = peeled || object
    if (fullName.startsWith(HEADS)) {
      const counts = parseTrack(track ?? '')
      refs.push({ fullName, name: fullName.slice(HEADS.length), kind: 'branch', hash, current: head === '*', upstream: stripRemotePrefix(upstream ?? ''), ...counts, merged: false, remote: null })
    } else if (fullName.startsWith(REMOTES)) {
      const parts = splitRemote(fullName.slice(REMOTES.length), remoteNames)
      if (!parts || parts.branch === 'HEAD') continue
      refs.push({ fullName, name: fullName.slice(REMOTES.length), kind: 'remote', hash, current: false, upstream: null, ahead: 0, behind: 0, merged: false, remote: parts.remote })
    } else if (fullName.startsWith(TAGS)) {
      refs.push({ fullName, name: fullName.slice(TAGS.length), kind: 'tag', hash, current: false, upstream: null, ahead: 0, behind: 0, merged: false, remote: null })
    }
  }
  return refs
}
