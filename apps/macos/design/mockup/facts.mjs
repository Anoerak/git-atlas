import { COMMITS, PEOPLE } from './data.mjs'

export const byId = Object.fromEntries(COMMITS.map((c) => [c.id, c]))
export const authorOf = (id) => PEOPLE[byId[id].who]

export function ancestors(id, out = new Set()) {
  if (out.has(id)) return out
  out.add(id)
  byId[id].p.forEach((p) => ancestors(p, out))
  return out
}

export const REFS = COMMITS.flatMap((c) => c.refs.map(([kind, name, both]) => ({ kind, name, both: !!both, tip: c.id })))
const isBranch = (r) => r.kind === 'head' || r.kind === 'local' || r.kind === 'remote'
export const branchesContaining = (id) => REFS.filter((r) => isBranch(r) && ancestors(r.tip).has(id))
export const tagsContaining = (id) => REFS.filter((r) => r.kind === 'tag' && ancestors(r.tip).has(id))

// Commits reachable from `tip` and not from `base`: the "ahead" side of a comparison.
export function exclusive(tip, base) {
  const skip = ancestors(base)
  return [...ancestors(tip)].filter((id) => !skip.has(id))
}

// Walking down the first-parent line of `tip`, the oldest commit that already contains `id`.
export function entryPoint(tip, id) {
  let at = tip
  while (byId[at].p[0] && ancestors(byId[at].p[0]).has(id)) at = byId[at].p[0]
  return at
}
