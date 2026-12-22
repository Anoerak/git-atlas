import type { RefBadge, RefRecord, RefsData, StashRecord } from '../model/ref.ts'

export interface BadgeIndex {
  refs: Map<string, RefRecord[]>
  stashes: Map<string, StashRecord[]>
  detachedHash: string | null
}

function push<T>(map: Map<string, T[]>, key: string, value: T): void {
  const list = map.get(key)
  if (list) list.push(value)
  else map.set(key, [value])
}

export function indexBadges(data: RefsData, showTags: boolean, showStashes: boolean): BadgeIndex {
  const refs = new Map<string, RefRecord[]>()
  for (const ref of [...data.branches, ...data.remotes, ...(showTags ? data.tags : [])]) push(refs, ref.hash, ref)
  const stashes = new Map<string, StashRecord[]>()
  if (showStashes) for (const stash of data.stashes) push(stashes, stash.base, stash)
  return { refs, stashes, detachedHash: data.head.name === null ? data.head.hash : null }
}

export function badgesFor(hash: string, index: BadgeIndex): RefBadge[] {
  const here = index.refs.get(hash) ?? []
  const remoteNames = new Set(here.filter((ref) => ref.kind === 'remote').map((ref) => ref.name))
  const paired = new Set<string>()
  const badges: RefBadge[] = []

  if (index.detachedHash === hash) badges.push({ label: 'HEAD', kind: 'head', both: false, remote: null })
  for (const ref of here.filter((item) => item.kind === 'branch')) {
    const both = ref.upstream !== null && remoteNames.has(ref.upstream)
    if (both && ref.upstream) paired.add(ref.upstream)
    badges.push({ label: ref.name, kind: ref.current ? 'head' : 'local', both, remote: null })
  }
  for (const ref of here.filter((item) => item.kind === 'remote' && !paired.has(item.name))) badges.push({ label: ref.name, kind: 'remote', both: false, remote: ref.remote })
  for (const ref of here.filter((item) => item.kind === 'tag')) badges.push({ label: ref.name, kind: 'tag', both: false, remote: null })
  for (const stash of index.stashes.get(hash) ?? []) badges.push({ label: stash.ref, kind: 'stash', both: false, remote: null })
  return badges.sort((a, b) => Number(b.kind === 'head') - Number(a.kind === 'head'))
}
