// node dump-reflog.mts <file with the reflog text> [current branch]
// What the Git Atlas extension's own reflog code makes of a reflog (read with its format), for every point in the history: the file's lines
// are dropped from the top one at a time, so each answer is what the code would say at that moment. JSON on stdout; the Swift tests compare.
// GIT_ATLAS_EXTENSION points at the extension folder (default: the git-atlas folder next to this project).
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const load = (file: string) => import(pathToFileURL(join(extension, 'src/core/reflog', file)).href)
const { readEntries } = await load('annotate.ts')
const { planUndo } = await load('undo-plan.ts')
const { entryText } = await load('describe.ts')

const lines = readFileSync(process.argv[2]!, 'utf8').split('\n').filter(Boolean)
const current = process.argv[3] || null
const answers = lines.map((_, skip) => {
  const entries = readEntries(lines.slice(skip).join('\n'), current)
  const { plan, reason } = planUndo(entries)
  return { entries, plan, reason, text: entries.map((e: { kind: string; subject: string }) => entryText(e.kind, e.subject)) }
})
console.log(JSON.stringify(answers))
