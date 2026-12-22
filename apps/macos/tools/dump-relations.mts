// node dump-relations.mts '<JSON {rows, pairs:[[tip, target], ...]}>'
// The extension's own relate() on the rows of a graph, one answer for each pair, as JSON on stdout. The Swift tests run it and compare.
// GIT_ATLAS_EXTENSION points at the extension folder (default: apps/vscode in this repository).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../vscode')
const { relate } = await import(pathToFileURL(join(extension, 'src/core/graph/relation.ts')).href)
const input = JSON.parse(process.argv[2]!)
console.log(JSON.stringify(input.pairs.map(([tip, target]: [string, string]) => relate(input.rows, tip, target) ?? null)))
