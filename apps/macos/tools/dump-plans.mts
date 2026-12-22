// node dump-plans.mts <repo> <JSON {moves: [[branch, to]], picks: [[hash, target]]}>
// What the Git Atlas extension's own readers say about moving a branch and about cherry-picking onto a branch, on one repository. The Swift
// tests build the repository, read the same plans with the port and compare every field. GIT_ATLAS_EXTENSION points at the extension
// folder (default: the git-atlas folder next to this project), GIT_BINARY at the git to use.
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const load = (file: string) => import(pathToFileURL(join(extension, 'src', file)).href)
const { createGitRunner } = await load('host/git/git-runner.ts')
const { readMovePlan } = await load('host/git/read-move-plan.ts')
const { readPickPlan } = await load('host/git/read-pick-plan.ts')

const git = createGitRunner(process.env.GIT_BINARY ?? '/usr/bin/git', process.argv[2]!)
const queries = JSON.parse(process.argv[3]!) as { moves: [string, string][]; picks: [string, string][] }
const moves = []
for (const [branch, to] of queries.moves) moves.push(await readMovePlan(git, branch, to))
const picks = []
for (const [hash, target] of queries.picks) picks.push(await readPickPlan(git, hash, target))
console.log(JSON.stringify({ moves, picks }))
