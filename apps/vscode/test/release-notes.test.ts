import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { CommitWithBody } from '../src/core/model/commit.ts'
import type { NotesData, NotesOptions } from '../src/core/model/notes.ts'
import { bannerText, conflictTitle, confirmLabel, fastForwardHint, incomingSummary, overlapText, stagedBlock } from '../src/core/merge/text.ts'
import { describeNotes } from '../src/core/notes/describe.ts'
import { buildReleaseNotes } from '../src/core/notes/markdown.ts'
import { codeSpans, parseNotes } from '../src/core/notes/preview.ts'
import { mergeTitle, splitByPullRequest } from '../src/core/notes/pull-requests.ts'

const id = (name: string) => name.padEnd(40, '0')
const commit = (name: string, subject: string, parents: string[], author = 'Mira Kovac', body = ''): CommitWithBody => ({
  hash: id(name),
  parents: parents.map(id),
  authorName: author,
  authorEmail: '',
  authorTime: 0,
  subject,
  body,
})

// mg merges device flow (2 commits), mp merges a fix (no title in the body), mainA was pushed straight to main.
const COMMITS = [
  commit('mg', 'Merge pull request #418 from harbor/feature/device-flow', ['mp', 'fb'], 'Sam Ito', 'Add the OAuth device flow.\n'),
  commit('fb', 'Wire the device flow into login', ['fa'], 'Sam Ito'),
  commit('fa', 'Add the device endpoint', ['x1'], 'Sam Ito'),
  commit('mp', 'Merge pull request #412 from harbor/fix/pagination-offset', ['mainA', 'pb']),
  commit('pb', 'Fix the pagination offset', ['x2']),
  commit('mainA', 'Bump dependencies', ['x3']),
]
const DATA: NotesData = { from: 'v2.8.0-rc.1', to: 'main', commits: COMMITS, truncated: false }
const OPTIONS: NotesOptions = { group: 'pull-request', hash: true, author: true, body: false }

test('a merge owns what its later parents bring in, and direct commits stay apart', () => {
  const { groups, other } = splitByPullRequest(COMMITS)
  assert.deepEqual(groups.map((group) => [group.number, group.title, group.commits.map((c) => c.subject)]), [
    [418, 'Add the OAuth device flow', ['Wire the device flow into login', 'Add the device endpoint']],
    [412, 'fix/pagination-offset', ['Fix the pagination offset']],
  ])
  assert.deepEqual(other.map((c) => c.subject), ['Bump dependencies'])
})

test('a merge made inside a pull request is not a heading of its own', () => {
  const inner = [
    commit('top', 'Merge pull request #7 from o/topic', ['base', 'tipB']),
    commit('tipB', 'Work after catching up', ['sync']),
    commit('sync', "Merge branch 'main' into topic", ['early', 'mainX']),
    commit('early', 'Early work', ['x']),
    commit('mainX', 'Unrelated main work', ['x']),
  ]
  const { groups } = splitByPullRequest(inner)
  assert.equal(groups.length, 1)
  assert.deepEqual(groups[0]!.commits.map((c) => c.subject), ['Work after catching up', 'Early work', 'Unrelated main work'])
})

test('merge titles: pull request body, branch name, or the merge subject', () => {
  assert.deepEqual(mergeTitle(COMMITS[0]!), { title: 'Add the OAuth device flow', number: 418 })
  assert.deepEqual(mergeTitle(COMMITS[3]!), { title: 'fix/pagination-offset', number: 412 })
  assert.deepEqual(mergeTitle(commit('m', "Merge branch 'release/2.8' into main", ['a', 'b'])), { title: 'release/2.8', number: null })
  assert.deepEqual(mergeTitle(commit('m', 'Combine everything', ['a', 'b'])), { title: 'Combine everything', number: null })
})

test('markdown grouped by pull request matches the approved layout', () => {
  const { markdown, lines, summary } = buildReleaseNotes(DATA, OPTIONS)
  assert.equal(
    markdown,
    [
      '## v2.8.0-rc.1...main',
      '',
      '### Add the OAuth device flow (#418)',
      '',
      `- Wire the device flow into login (\`${id('fb').slice(0, 7)}\`, Sam I.)`,
      `- Add the device endpoint (\`${id('fa').slice(0, 7)}\`, Sam I.)`,
      '',
      '### fix/pagination-offset (#412)',
      '',
      `- Fix the pagination offset (\`${id('pb').slice(0, 7)}\`, Mira K.)`,
      '',
      '### Other changes',
      '',
      `- Bump dependencies (\`${id('mainA').slice(0, 7)}\`, Mira K.)`,
      '',
    ].join('\n'),
  )
  assert.equal(lines, 14)
  assert.deepEqual(summary, { commits: 6, changes: 4, pullRequests: 2, authors: 2 })
})

test('the hash, author and body switches change the lines', () => {
  const plain = buildReleaseNotes(DATA, { ...OPTIONS, hash: false, author: false }).markdown
  assert.ok(plain.includes('- Wire the device flow into login\n'))
  const withBody = buildReleaseNotes({ ...DATA, commits: [commit('a', 'Add thing', ['x'], 'Mira Kovac', 'Why it matters.\n\nMore detail.')] }, { ...OPTIONS, group: 'none', body: true }).markdown
  assert.ok(withBody.includes('- Add thing (`a000000`, Mira K.)\n  Why it matters.\n  More detail.\n'))
})

test('group by author lists people in order of first appearance and leaves merges out', () => {
  const { markdown } = buildReleaseNotes(DATA, { ...OPTIONS, group: 'author' })
  assert.deepEqual(markdown.split('\n').filter((row) => row.startsWith('###')), ['### Sam Ito', '### Mira Kovac'])
  assert.ok(!markdown.includes('Merge pull request'))
  assert.ok(!markdown.includes('Sam I.'))
})

test('no grouping gives one flat list, and an empty range gives only the title', () => {
  const flat = buildReleaseNotes(DATA, { ...OPTIONS, group: 'none' }).markdown
  assert.equal(flat.split('\n').filter((row) => row.startsWith('- ')).length, 4)
  assert.equal(buildReleaseNotes({ ...DATA, commits: [] }, OPTIONS).markdown, '## v2.8.0-rc.1...main\n')
})

test('the summary sentences name the counts and the headings', () => {
  const { summary } = buildReleaseNotes(DATA, OPTIONS)
  assert.deepEqual(describeNotes(summary, 'pull-request'), ['6 commits in the range.', '4 changes in 2 pull requests by 2 authors. The 2 merge commits become headings.'])
  assert.deepEqual(describeNotes({ commits: 1, changes: 1, pullRequests: 1, authors: 1 }, 'pull-request')[1], '1 change in 1 pull request by 1 author. The 1 merge commit becomes a heading.')
  assert.deepEqual(describeNotes(summary, 'author'), ['6 commits in the range.', '4 changes by 2 authors.'])
})

test('the notes summary says when the range was cut', () => {
  const summary = { commits: 2500, changes: 2500, pullRequests: 0, authors: 3 }
  assert.equal(describeNotes(summary, 'none').length, 2)
  assert.equal(describeNotes(summary, 'none', true).at(-1), 'Only the newest 2000 commits are included.')
})

test('the merge texts count commits, files and conflicts', () => {
  const base = { supported: true, base: 'main', target: 'topic', conflicts: [] as string[], error: null, incoming: [], incomingCount: 4, files: 5, additions: 548, deletions: 2, fastForward: false, overlap: [] as string[], staged: [] as string[], uncommitted: 6 }
  assert.equal(incomingSummary(base), '4 commits come in · 5 files change')
  assert.equal(incomingSummary({ ...base, incomingCount: 1, files: 1 }), '1 commit comes in · 1 file changes')
  assert.equal(incomingSummary({ ...base, incomingCount: 0 }), 'Already up to date. Nothing to merge.')
  assert.equal(confirmLabel(null), 'Merge')
  assert.equal(confirmLabel({ ...base, conflicts: ['a'] }), 'Merge, then resolve 1 conflict')
  assert.equal(confirmLabel({ ...base, conflicts: ['a', 'b'] }), 'Merge, then resolve 2 conflicts')
  assert.equal(conflictTitle(1), '1 file would conflict')
  assert.equal(overlapText(base), 'Your 6 uncommitted changes do not overlap with this merge')
  assert.equal(overlapText({ ...base, overlap: ['a.ts'] }), '1 of your 6 uncommitted changes is in files this merge also changes')
  assert.equal(stagedBlock(base, 'ff'), null)
  const staged = { ...base, staged: ['a.ts', 'b.ts'] }
  assert.equal(stagedBlock(staged, 'ff'), '2 staged changes block a merge commit. Commit, stash or unstage them first.')
  assert.equal(stagedBlock({ ...staged, staged: ['a.ts'] }, 'ff'), '1 staged change blocks a merge commit. Commit, stash or unstage it first.')
  assert.equal(stagedBlock({ ...staged, fastForward: true }, 'ff'), null)
  assert.notEqual(stagedBlock({ ...staged, fastForward: true }, 'no-ff'), null)
  assert.equal(stagedBlock({ ...staged, incomingCount: 0 }, 'ff'), null)
  assert.match(fastForwardHint(base), /merge commit is created anyway/)
  assert.match(fastForwardHint({ ...base, fastForward: true }), /fast-forward/)
  assert.equal(bannerText({ ...base, incomingCount: 0 }), null)
  assert.equal(bannerText({ ...base, supported: false }), null)
  assert.equal(bannerText({ ...base, error: 'refusing to merge unrelated histories' })!.title, 'Cannot be merged')
  assert.equal(bannerText({ ...base, conflicts: ['x'] })!.title, 'Would conflict in 1 file')
  assert.deepEqual(bannerText(base)!.text.slice(0, 4), ['Merging ', { bold: 'topic' }, ' into ', { bold: 'main' }])
  assert.equal(bannerText(base)!.title, 'Merges cleanly')
})

test('the notes preview reads headings, items and indented body lines', () => {
  const blocks = parseNotes('## v1...main\n\n### Add flow (#7)\n\n- Wire it (`abc1234`, Sam I.)\n  Because.\n  More.\n- Next\n')
  assert.deepEqual(blocks, [
    { kind: 'title', text: 'v1...main' },
    { kind: 'heading', text: 'Add flow (#7)' },
    { kind: 'item', text: 'Wire it (`abc1234`, Sam I.)', body: ['Because.', 'More.'] },
    { kind: 'item', text: 'Next', body: [] },
  ])
  assert.deepEqual(codeSpans('Wire it (`abc1234`, Sam I.)'), [{ text: 'Wire it (', code: false }, { text: 'abc1234', code: true }, { text: ', Sam I.)', code: false }])
})
