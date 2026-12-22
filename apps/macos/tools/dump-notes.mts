// node dump-notes.mts
// What the Git Atlas extension's own release notes code writes for fixed commits and options: the Markdown, the counts, the sentences under
// the options, the blocks of the preview, code spans and short names. The Swift tests read the cases from here and compare.
// GIT_ATLAS_EXTENSION points at the extension folder (default: the git-atlas folder next to this project).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const load = (file: string) => import(pathToFileURL(join(extension, file)).href)
const { buildReleaseNotes } = await load('src/core/notes/markdown.ts')
const { describeNotes } = await load('src/core/notes/describe.ts')
const { parseNotes, codeSpans } = await load('src/core/notes/preview.ts')
const { shortName } = await load('src/core/format/name.ts')

const commit = (hash: string, subject: string, parents: string[], authorName: string, body = '') => ({ hash, parents, authorName, authorEmail: `${authorName.split(' ')[0]!.toLowerCase()}@example.com`, authorTime: 1, subject, body })
// Newest first. m2 is a pull request merge whose branch holds f3, f2 and f1; m1 merges a plain branch holding g1; d2 and d1 are direct.
const history = [
  commit('m2m2m2m', 'Merge pull request #12 from ada/rate-limits', ['m1m1m1m', 'f3f3f3f'], 'Grace Hopper', 'Add rate limiting.\n'),
  commit('f3f3f3f', 'Add the limiter', ['f2f2f2f'], 'Ada Lovelace'),
  commit('f2f2f2f', 'Fix the table', ['f1f1f1f'], 'Ada Lovelace', 'Detail line one\n\n  Detail line two  \n'),
  commit('f1f1f1f', 'Add the table', ['m1m1m1m'], 'Ada Lovelace'),
  commit('m1m1m1m', "Merge branch 'feature/x' into main", ['d2d2d2d', 'g1g1g1g'], 'Grace Hopper'),
  commit('g1g1g1g', 'Tweak x', ['d1d1d1d'], 'Grace Hopper', 'Why `x` changed'),
  commit('d2d2d2d', 'Direct push with `code`', ['d1d1d1d'], 'jean-luc  Picard'),
  commit('d1d1d1d', 'Direct push', ['b0b0b0b'], 'Ada Lovelace'),
]
const linear = [commit('l2l2l2l', 'Second', ['l1l1l1l'], 'Mira Kovac', 'Body\n'), commit('l1l1l1l', 'First', ['l0l0l0l'], 'Mira Kovac')]
const noTitle = [
  commit('n2n2n2n', 'Merge pull request #7 from org/branch-name', ['n1n1n1n', 'n3n3n3n'], 'Ada Lovelace', ''),
  commit('n3n3n3n', 'On the branch', ['n1n1n1n'], 'Ada Lovelace'),
  commit('n1n1n1n', 'Base work', ['n0n0n0n'], 'Ada Lovelace'),
]
const O = (group: string, hash: boolean, author: boolean, body: boolean) => ({ group, hash, author, body })
const cases = [
  ['history, by pull request, hash and author', history, O('pull-request', true, true, false), false],
  ['history, by pull request, bodies only', history, O('pull-request', false, false, true), true],
  ['history, by author', history, O('author', true, true, true), false],
  ['history, by author, plain', history, O('author', false, false, false), false],
  ['history, no grouping', history, O('none', true, true, false), false],
  ['history, no grouping, bodies', history, O('none', true, false, true), false],
  ['history, no grouping, author only', history, O('none', false, true, false), false],
  ['linear, by pull request', linear, O('pull-request', true, true, true), false],
  ['linear, by author', linear, O('author', true, true, false), false],
  ['merge without a title', noTitle, O('pull-request', true, true, false), false],
  ['nothing, by pull request', [], O('pull-request', true, true, false), false],
  ['nothing, no grouping', [], O('none', true, true, false), false],
] as const
const results = cases.map(([name, commits, options, truncated]) => {
  const result = buildReleaseNotes({ from: 'v1.0', to: 'main', commits, truncated }, options)
  return { name, commits, options, truncated, result, describe: describeNotes(result.summary, options.group, truncated), blocks: parseNotes(result.markdown) }
})
const texts = ['plain', 'a `b` c', '`only`', 'two `a` and `b`', 'lone ` tick', 'empty `` span', '', '`a`b`c`']
const names = ['Mira Kovac', 'Ada', '  ', '', 'Jean-Luc  Picard  ', 'émile zola', 'Anna Karenina Tolstoy', 'ßeta ßigma']
console.log(JSON.stringify({ cases: results, spans: texts.map((text) => ({ text, spans: codeSpans(text) })), names: names.map((name) => ({ name, short: shortName(name) })) }))
