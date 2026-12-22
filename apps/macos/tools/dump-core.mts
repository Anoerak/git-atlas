// node dump-core.mts <repo> <filter json> <limit> [hash,hash,...]
// What the VS Code extension computes for a repository: its graph rows, its status and the details of the commits asked for, as JSON on stdout.
// The Swift tests run it on their fixture repositories and compare. GIT_ATLAS_EXTENSION points at the extension folder
// (default: the git-atlas folder next to this project), GIT_BINARY at the git to use.
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const [repo, filterJson, limitText, hashList] = process.argv.slice(2)
if (!repo || !filterJson || !limitText) {
  console.error('usage: dump-core.mts <repo> <filter json> <limit>')
  process.exit(2)
}

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const load = (file: string) => import(pathToFileURL(join(extension, 'src', file)).href)

const { createGitRunner } = await load('host/git/git-runner.ts')
const { readGraph } = await load('host/git/read-graph.ts')
const { readStatus } = await load('host/git/read-status.ts')
const { readCommit } = await load('host/git/read-commit.ts')

const git = createGitRunner(process.env.GIT_BINARY ?? '/usr/bin/git', repo)
const graph = await readGraph(git, JSON.parse(filterJson), Number(limitText))
const status = await readStatus(git)
const commits: Record<string, unknown> = {}
for (const hash of (hashList ?? '').split(',').filter(Boolean)) commits[hash] = await readCommit(git, hash)
process.stdout.write(JSON.stringify({ graph, status, commits }))
