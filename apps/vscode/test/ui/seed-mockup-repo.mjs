// Builds the mock-up's invented repository (harbor-api) as a real git repository, so the real UI and the
// approved artboards show the same history. Trees are written with plumbing: each commit's diff against its
// first parent has the listed files and line counts, whatever the merge would really produce.
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { COMMITS, PEOPLE, WIP, fileObj } from '../../design/mockup/data.mjs'

const BASE_LINES = 400
const IDENTITY = { GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_NOSYSTEM: '1' }

export function seedMockupRepo(dir) {
  rmSync(dir, { recursive: true, force: true })
  mkdirSync(dir, { recursive: true })
  const git = (args, options = {}) =>
    execFileSync('git', args, { cwd: dir, env: { ...process.env, ...IDENTITY, ...options.env }, input: options.input, encoding: 'utf8', stdio: ['pipe', 'pipe', 'pipe'] }).trim()
  git(['init', '-q', '-b', 'main'])
  git(['remote', 'add', 'origin', 'git@github.com:lumen-labs/harbor-api.git'])

  const files = COMMITS.flatMap((commit) => commit.files.map(fileObj))
  const addedAnywhere = new Set(files.filter((file) => file.st === 'A').map((file) => file.path))
  const rootSeed = [...new Set([...files, ...WIP.staged.concat(WIP.changed).map(([st, path]) => ({ st, path }))].filter((file) => file.st !== 'A' && !addedAnywhere.has(file.path)).map((file) => file.path))]

  const lines = (tag, count) => Array.from({ length: count }, (_, index) => `${tag} line ${index + 1}`)
  const blob = (content) => git(['hash-object', '-w', '--stdin'], { input: content.join('\n') + '\n' })
  // Replaces `dels` lines with `adds` new ones, so the diff against the old content is exactly +adds -dels.
  const edit = (content, adds, dels, tag) => {
    const start = Math.min(content.length - Math.min(dels, content.length), (tag.length * 7) % Math.max(1, content.length))
    return [...content.slice(0, start), ...lines(tag, adds), ...content.slice(start + Math.min(dels, content.length))]
  }

  const tip = new Map()
  const treeOf = (state) => {
    const index = join(dir, '.git', 'seed-index')
    const env = { GIT_INDEX_FILE: index }
    rmSync(index, { force: true })
    const entries = [...state].map(([path, content]) => `100644 blob ${blob(content)}\t${path}`).join('\n')
    git(['update-index', '--add', '--index-info'], { env, input: entries + '\n' })
    return git(['write-tree'], { env })
  }

  const states = new Map()
  for (const commit of [...COMMITS].reverse()) {
    const parent = commit.p[0] ? states.get(commit.p[0]) : new Map(rootSeed.map((path) => [path, lines(path, path === 'docs/rate-limit-draft.md' ? 31 : BASE_LINES)]))
    const state = new Map(parent)
    for (const file of commit.files.map(fileObj)) {
      const old = state.get(file.path)
      state.set(file.path, old && file.st !== 'A' ? edit(old, file.add, file.del, `${commit.sha} ${file.path}`) : lines(`${commit.sha} ${file.path}`, file.add))
    }
    states.set(commit.id, state)
    const person = PEOPLE[commit.who]
    const when = `@${Math.floor(Date.now() / 1000) - commit.min * 60} +0000`
    const env = { GIT_AUTHOR_NAME: person.name, GIT_AUTHOR_EMAIL: `${commit.who}@lumen-labs.example`, GIT_AUTHOR_DATE: when, GIT_COMMITTER_NAME: person.name, GIT_COMMITTER_EMAIL: `${commit.who}@lumen-labs.example`, GIT_COMMITTER_DATE: when }
    const parents = commit.p.flatMap((id) => ['-p', tip.get(id)])
    tip.set(commit.id, git(['commit-tree', treeOf(state), ...parents, '-m', commit.body ? `${commit.s}\n\n${commit.body}` : commit.s], { env }))
  }

  const head = COMMITS.find((commit) => commit.refs.some(([kind]) => kind === 'head'))
  const headName = head.refs.find(([kind]) => kind === 'head')[1]
  const track = (name) => {
    git(['config', `branch.${name}.remote`, 'origin'])
    git(['config', `branch.${name}.merge`, `refs/heads/${name}`])
  }
  for (const commit of COMMITS) {
    for (const [kind, name, both] of commit.refs) {
      const hash = tip.get(commit.id)
      if (kind === 'head' || kind === 'local') git(['update-ref', `refs/heads/${name}`, hash])
      if (kind === 'head') track(name)
      if (kind === 'local' && both) track(name)
      if (kind === 'remote') git(['update-ref', `refs/remotes/${name}`, hash])
      if (kind === 'local' && both) git(['update-ref', `refs/remotes/origin/${name}`, hash])
      if (kind === 'tag') git(['update-ref', `refs/tags/${name}`, hash])
    }
  }

  const stashed = COMMITS.find((commit) => commit.refs.some(([kind]) => kind === 'stash'))
  if (stashed) {
    git(['checkout', '-q', '-b', 'seed-stash', tip.get(stashed.id)])
    appendFile(dir, 'src/rate-limit/limiter.ts', lines('stashed jitter', 3))
    git(['stash', 'push', '-q', '-m', 'retry-after jitter'], { env: { GIT_AUTHOR_NAME: 'Mira Kovac', GIT_AUTHOR_EMAIL: 'mira@lumen-labs.example', GIT_COMMITTER_NAME: 'Mira Kovac', GIT_COMMITTER_EMAIL: 'mira@lumen-labs.example' } })
  }
  git(['symbolic-ref', 'HEAD', `refs/heads/${headName}`])
  git(['reset', '-q', '--hard'])
  if (stashed) git(['branch', '-q', '-D', 'seed-stash'])

  const state = states.get(head.id)
  const rewrite = (path, content) => {
    mkdirSync(dirname(join(dir, path)), { recursive: true })
    writeFileSync(join(dir, path), content.join('\n') + '\n')
  }
  for (const [st, path, add, del] of WIP.staged) {
    rewrite(path, st === 'A' ? lines(path, add) : edit(state.get(path), add, del, `staged ${path}`))
    git(['add', '--', path])
  }
  for (const [st, path, add, del] of WIP.changed) {
    if (st === 'D') rmSync(join(dir, path))
    else rewrite(path, edit(state.get(path), add, del, `wip ${path}`))
  }
  for (const [, path, add] of WIP.untracked) rewrite(path, lines(path, add))
  return { dir, head: tip.get(head.id), tips: Object.fromEntries(tip) }
}

function appendFile(dir, path, extra) {
  const full = join(dir, path)
  writeFileSync(full, readFileSync(full, { encoding: 'utf8' }) + extra.join('\n') + '\n')
}
