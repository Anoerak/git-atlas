// node make-harbor-fixture.mts <folder>
// Builds the mock-up's invented repositories (harbor-api and three small ones) from design/mockup/data.mjs, so the app can be
// compared with the approved board on the same history. Commit times are relative to the mock-up's clock: run the app with
// GITATLAS_NOW=2026-12-15T18:00:00. Nothing here is real data.
import { execFileSync } from 'node:child_process'
import { mkdirSync, rmSync, utimesSync, writeFileSync, readFileSync, unlinkSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { COMMITS, NOW, PEOPLE, WIP } from '../design/mockup/data.mjs'

const out = process.argv[2]
if (!out) {
  console.error('usage: make-harbor-fixture.mts <folder>')
  process.exit(2)
}
const BASE_ENV = { ...process.env, GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_SYSTEM: '/dev/null' }
const nowSeconds = Math.floor(NOW.getTime() / 1000)

function git(repo: string, args: string[], env: Record<string, string> = {}, input?: string): string {
  return execFileSync('/usr/bin/git', args, { cwd: repo, env: { ...BASE_ENV, ...env }, input, encoding: 'utf8' }).trim()
}
const fresh = (name: string): string => {
  const repo = join(out, name)
  rmSync(repo, { recursive: true, force: true })
  mkdirSync(repo, { recursive: true })
  git(repo, ['init', '-q', '-b', 'main'])
  return repo
}
const lines = (path: string, count: number, tag: string): string[] => Array.from({ length: count }, (_, i) => `// ${path} ${tag} ${i + 1}`)
const write = (repo: string, path: string, content: string[]): void => {
  mkdirSync(dirname(join(repo, path)), { recursive: true })
  writeFileSync(join(repo, path), content.join('\n') + '\n')
}

// Files whose first appearance is a modification existed before the history shown, so they start with enough lines to delete from.
const chrono = [...COMMITS].sort((a, b) => b.min - a.min)
const seen = new Set<string>()
const existing = new Map<string, number>([['docs/rate-limit-draft.md', 31]])
for (const c of chrono) {
  for (const spec of c.files) {
    const [status, path] = spec.split('|')
    if (!seen.has(path)) {
      seen.add(path)
      if (status === 'M' && !existing.has(path)) existing.set(path, 400)
    }
  }
}

const repo = fresh('harbor-api')
const index = join(repo, '.git', 'scratch-index')
const trees = new Map<string, Map<string, string[]>>()
const hashes = new Map<string, string>()
for (const c of chrono) {
  const files = new Map(c.p[0] ? trees.get(c.p[0]) : [])
  const changed: string[] = []
  if (c.p.length === 0) for (const [path, count] of existing) { files.set(path, lines(path, count, 'base')); changed.push(path) }
  for (const spec of c.files) {
    const [status, path, added, removed] = spec.split('|')
    files.set(path, [...(files.get(path) ?? []).slice(Number(removed)), ...lines(path, Number(added), c.id)])
    changed.push(path)
  }
  const env = { GIT_INDEX_FILE: index }
  if (c.p[0]) git(repo, ['read-tree', hashes.get(c.p[0])!], env)
  else rmSync(index, { force: true })
  for (const path of changed) {
    const blob = git(repo, ['hash-object', '-w', '--stdin'], env, files.get(path)!.join('\n') + '\n')
    git(repo, ['update-index', '--add', '--cacheinfo', `100644,${blob},${path}`], env)
  }
  const when = `${nowSeconds - c.min * 60} +0000`
  const person = { name: PEOPLE[c.who].name, email: `${c.who}@harbor.example` }
  const commitEnv = { ...env, GIT_AUTHOR_NAME: person.name, GIT_AUTHOR_EMAIL: person.email, GIT_AUTHOR_DATE: when, GIT_COMMITTER_NAME: person.name, GIT_COMMITTER_EMAIL: person.email, GIT_COMMITTER_DATE: when }
  const message = c.body ? `${c.s}\n\n${c.body}` : c.s
  const hash = git(repo, ['commit-tree', git(repo, ['write-tree'], env), ...c.p.flatMap((p: string) => ['-p', hashes.get(p)!]), '-F', '-'], commitEnv, message)
  hashes.set(c.id, hash)
  trees.set(c.id, files)
}
rmSync(index, { force: true })

git(repo, ['config', 'remote.origin.url', 'https://harbor.example/harbor-api.git'])
git(repo, ['config', 'remote.origin.fetch', '+refs/heads/*:refs/remotes/origin/*'])
for (const c of COMMITS) {
  const hash = hashes.get(c.id)!
  for (const [kind, name, both] of c.refs as [string, string, boolean?][]) {
    if (kind === 'head' || kind === 'local') {
      git(repo, ['update-ref', `refs/heads/${name}`, hash])
      if (both) git(repo, ['update-ref', `refs/remotes/origin/${name}`, hash])
      if (both || kind === 'head') {
        git(repo, ['config', `branch.${name}.remote`, 'origin'])
        git(repo, ['config', `branch.${name}.merge`, `refs/heads/${name}`])
      }
    } else if (kind === 'remote') git(repo, ['update-ref', `refs/${name.startsWith('origin/') ? 'remotes/' : ''}${name}`, hash])
    else if (kind === 'tag') git(repo, ['update-ref', `refs/tags/${name}`, hash])
    else if (kind === 'stash') {
      const tree = git(repo, ['rev-parse', `${hash}^{tree}`])
      const env = { GIT_AUTHOR_NAME: PEOPLE[c.who].name, GIT_AUTHOR_EMAIL: `${c.who}@harbor.example`, GIT_COMMITTER_NAME: PEOPLE[c.who].name, GIT_COMMITTER_EMAIL: `${c.who}@harbor.example`, GIT_AUTHOR_DATE: `${nowSeconds - 60 * 60} +0000`, GIT_COMMITTER_DATE: `${nowSeconds - 60 * 60} +0000` }
      const idx = git(repo, ['commit-tree', tree, '-p', hash, '-m', 'index on feature/rate-limiter'], env)
      const stash = git(repo, ['commit-tree', tree, '-p', hash, '-p', idx, '-m', 'On feature/rate-limiter: park the limiter experiment'], env)
      git(repo, ['update-ref', '--create-reflog', '-m', 'On feature/rate-limiter: park the limiter experiment', 'refs/stash', stash])
    }
  }
}
git(repo, ['symbolic-ref', 'HEAD', 'refs/heads/feature/rate-limiter'])
git(repo, ['read-tree', 'HEAD'])
git(repo, ['checkout-index', '-a', '-f'])

const edit = (path: string, added: number, removed: number): void => {
  const current = readFileSync(join(repo, path), 'utf8').split('\n').filter(Boolean)
  write(repo, path, [...current.slice(removed), ...lines(path, added, 'wip')])
}
for (const [, path, added, removed] of WIP.staged) {
  if (git(repo, ['ls-files', path]) === '') write(repo, path, lines(path, added, 'wip'))
  else edit(path, added, removed)
  git(repo, ['add', '--', path])
}
for (const [status, path, added, removed] of WIP.changed) {
  if (status === 'D') unlinkSync(join(repo, path))
  else edit(path, added, removed)
}
for (const [, path, added] of WIP.untracked) write(repo, path, lines(path, added, 'wip'))
const fetched = new Date((nowSeconds - 120) * 1000)
writeFileSync(join(repo, '.git', 'FETCH_HEAD'), '')
utimesSync(join(repo, '.git', 'FETCH_HEAD'), fetched, fetched)

for (const [name, untracked] of [['pixel-forge', 1], ['copper-ui', 2], ['meadow-cli', 0]] as const) {
  const small = fresh(name)
  write(small, 'README.md', [`# ${name}`])
  git(small, ['add', '.'])
  git(small, ['commit', '-q', '-m', 'Start'], { GIT_AUTHOR_NAME: PEOPLE.mira.name, GIT_AUTHOR_EMAIL: 'mira@harbor.example', GIT_COMMITTER_NAME: PEOPLE.mira.name, GIT_COMMITTER_EMAIL: 'mira@harbor.example' })
  for (let i = 0; i < untracked; i++) write(small, `notes-${i + 1}.txt`, ['draft'])
}
console.log('fixtures in', out)
