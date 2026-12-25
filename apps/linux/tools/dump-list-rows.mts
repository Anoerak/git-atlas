// node dump-list-rows.mts <input.json>
// The extension's own list rows and date headings (core/graph/list-rows.ts and buckets.ts), run on graph rows and cases given in a JSON
// file, as tab separated lines on stdout: for each case the rows it makes, written as short words, and for each date its heading. The Rust tests run
// it and compare. Run it with TZ and LC_ALL set the way the Rust side expects. GIT_ATLAS_EXTENSION points at the extension folder
// (default: apps/vscode).
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../vscode')
const load = (file: string) => import(pathToFileURL(join(extension, 'src/core/graph', file)).href)
const { buildListRows } = await load('list-rows.ts')
const { bucketOf } = await load('buckets.ts')

const input = JSON.parse(readFileSync(process.argv[2]!, 'utf8'))

const word = (row: any): string => {
  if (row.type === 'commit') return `c:${row.row.hash}`
  if (row.type === 'run') return `run:${row.id}:${row.rows.length}`
  return `sep:${row.label}:${row.count}:${row.segments.length}`
}

const lines: string[] = []
for (const one of input.cases ?? []) {
  const context = { now: one.context.now, selected: one.context.selected ?? null, headHash: one.context.headHash ?? null, pinned: new Set(one.context.pinned ?? []), expanded: new Set(one.context.expanded ?? []) }
  lines.push(['case', one.name, ...buildListRows(input.graph.rows, one.view, context).map(word)].join('\t'))
}
for (const one of input.buckets ?? []) {
  const bucket = bucketOf(one.epoch, one.nowMs, 'en-US')
  lines.push(['bucket', bucket.rank, bucket.label].join('\t'))
}
console.log(lines.join('\n'))
