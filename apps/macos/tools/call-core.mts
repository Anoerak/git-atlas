// node call-core.mts <module under the extension's src> <exported function> <JSON array of arguments>
// Calls one pure function of the Git Atlas extension and prints its result as JSON, so a Swift test can compare its port on the same
// input. GIT_ATLAS_EXTENSION points at the extension folder (default: apps/vscode in this repository).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../vscode')
const module = await import(pathToFileURL(join(extension, 'src', process.argv[2]!)).href)
console.log(JSON.stringify(module[process.argv[3]!](...JSON.parse(process.argv[4]!)) ?? null))
