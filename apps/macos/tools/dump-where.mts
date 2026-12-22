// node dump-where.mts
// What the Git Atlas extension's own "where did this go" code writes for fixed facts: the steps, the stats, the copyable text, and its
// relative times. The Swift tests read the cases from here and compare.
// GIT_ATLAS_EXTENSION points at the extension folder (default: the git-atlas folder next to this project).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const load = (file: string) => import(pathToFileURL(join(extension, file)).href)
const { buildWhere } = await load('src/core/tree/where.ts')
const { relativeTime } = await load('src/core/format/time.ts')

const NOW = 1_800_000_000
const ago = (seconds: number) => NOW - seconds
const DAY = 86400
const info = (hash: string, subject: string, author: string, seconds: number) => ({ hash, subject, author, time: ago(seconds) })
const facts = (over: Record<string, unknown>) => ({
  commit: info('abc1234def5678', 'Add the limiter', 'Ada Lovelace', 3 * DAY),
  base: 'main', inBase: true, direct: false, writtenOn: 'feature/limiter', merge: null, reached: [], have: ['main', 'origin/main'], missing: [], tags: [], latestTag: null,
  ...over,
})

const cases = [
  ['direct commit, released', facts({ direct: true, writtenOn: null, have: ['main', 'origin/main', 'release/1.2'], missing: ['feature/x'], tags: [{ name: 'v1.0', time: ago(DAY) }, { name: 'v1.1', time: ago(2 * 3600) }], latestTag: { name: 'v1.1', time: ago(2 * 3600) } })],
  ['pull request merge, reached a release branch', facts({
    merge: info('def5678abc1234', 'Merge pull request #12 from ada/rate-limits', 'Grace Hopper', 2 * DAY),
    reached: [{ branch: 'release/1.2', via: info('9999999aaaaaaa', "Merge branch 'hotfix/limits' into release/1.2", 'jean-luc  Picard', 3600) }, { branch: 'origin/staging', via: info('8888888bbbbbbb', 'Update staging', 'Ada Lovelace', 59) }],
    have: ['main', 'origin/main', 'release/1.2', 'origin/staging', 'feature/limiter'], missing: ['old-branch'],
    tags: [{ name: 'v2.0', time: ago(5 * 3600) }], latestTag: { name: 'v2.0', time: ago(5 * 3600) } })],
  ['merged, tag cut before it', facts({ merge: info('def5678abc1234', "Merge branch 'feature/limiter' into main", 'Grace Hopper', 2 * DAY), latestTag: { name: 'v1.0', time: ago(40 * DAY) } })],
  ['not in the main branch yet', facts({ inBase: false, have: ['feature/limiter'], missing: ['main', 'origin/main'], latestTag: { name: 'v1.0', time: ago(400 * DAY) } })],
  ['no tags, no main branch, no branch of its own', facts({ base: null, inBase: false, writtenOn: null, have: [], missing: [], latestTag: null })],
  ['squash merge number in the commit subject', facts({ commit: info('abc1234def5678', 'Fix the table (#34)', 'Mira Kovac', 90), direct: true, writtenOn: null, have: ['main'], tags: [{ name: 'v0.9', time: ago(1) }], latestTag: { name: 'v0.9', time: ago(1) } })],
  ['remote-tracking merge', facts({ reached: [{ branch: 'develop', via: info('7777777ccccccc', "Merge remote-tracking branch 'origin/main' into develop", 'Ada Lovelace', 7 * DAY) }], merge: info('def5678abc1234', 'Merge pull request #5 from ada/x', 'Ada Lovelace', 29 * DAY) })],
]

const seconds = [0, 1, 59, 60, 89, 90, 149, 150, 3599, 3600, 5400, 86399, 86400, 129600, 7 * DAY - 1, 7 * DAY, 29 * DAY, 30 * DAY, 45 * DAY, 364 * DAY, 365 * DAY, 800 * DAY]

console.log(JSON.stringify({
  now: NOW,
  cases: cases.map(([name, f]) => ({ name, facts: f, data: buildWhere(f, NOW * 1000) })),
  times: seconds.map((elapsed) => ({ elapsed, text: relativeTime(ago(elapsed), NOW * 1000) })),
}))
