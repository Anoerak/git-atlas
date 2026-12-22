// node dump-focus.mts '<JSON {rows, refs, queries:[{tip, isCurrent}]}>'
// The extension's own focus code on the rows of a graph: the commits that light up for each query, and the lane keys of those, as sorted
// arrays; and the main branch it measures against. The Swift tests run it and compare. GIT_ATLAS_EXTENSION points at the extension folder
// (default: apps/vscode in this repository).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../vscode')
const load = (file: string) => import(pathToFileURL(join(extension, 'src/core', file)).href)
const { baseTip, focusKeys, focusSet } = await load('graph/focus.ts')
const { WIP_HASH } = await load('model/graph.ts')

const input = JSON.parse(process.argv[2]!)
const base = baseTip(input.refs)
// The extension names the uncommitted row differently from the Kit.
const plain = (hashes: Iterable<string>) => [...hashes].map((hash) => (hash === WIP_HASH ? 'wip' : hash)).sort()
const queries = input.queries.map((query: { tip: string; isCurrent: boolean }) => {
  const set = focusSet(input.rows, query.tip, base?.hash ?? null, query.isCurrent)
  return { hashes: plain(set), keys: [...focusKeys(set)].sort() }
})
console.log(JSON.stringify({ base: base ?? null, queries }))
