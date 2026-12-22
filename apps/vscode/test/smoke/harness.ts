import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import type { ActionResult, AtlasAction } from '../../src/core/protocol/actions.ts'
import { runAction } from '../../src/host/actions/run-action.ts'
import { createGitRunner } from '../../src/host/git/git-runner.ts'
import type { ManagedRepo } from '../../src/host/repos/repo-registry.ts'
import { answers } from './vscode-stub.ts'

// Isolated from the machine's git configuration so signing or hooks cannot interfere.
const IDENTITY = {
  GIT_AUTHOR_NAME: 'Ada Tester',
  GIT_AUTHOR_EMAIL: 'ada@example.com',
  GIT_COMMITTER_NAME: 'Ada Tester',
  GIT_COMMITTER_EMAIL: 'ada@example.com',
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
}

const roots: string[] = []
process.on('exit', () => roots.forEach((root) => rmSync(root, { recursive: true, force: true })))

export function sh(cwd: string, args: string[]): string {
  return execFileSync('git', args, { cwd, env: { ...process.env, ...IDENTITY }, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })
}

export interface Fixture {
  root: string
  dir: string
  remote: string
  repo: ManagedRepo
  git(...args: string[]): string
  write(path: string, text: string): void
  // Writes, stages and commits one file; returns the new commit hash.
  commit(path: string, text: string, message: string): string
  // A second clone pushes to the remote, as a teammate would.
  pushFromElsewhere(path: string, text: string, message: string): void
}

// Mirrors the built-in git extension: its arguments go straight to git, and a failure is an Error that says
// "Failed to execute git" and keeps the reason in `stderr`.
export function fakeApi(dir: string): ManagedRepo['api'] {
  const run = (args: string[]): Promise<void> => {
    try {
      sh(dir, args)
      return Promise.resolve()
    } catch (error) {
      return Promise.reject(Object.assign(new Error('Failed to execute git'), { stderr: String((error as { stderr?: unknown }).stderr ?? '') }))
    }
  }
  const api = {
    fetch: (options: { all?: boolean }) => run(['fetch', '-q', ...(options.all ? ['--all'] : [])]),
    pull: () => run(['pull']),
    // The fourth argument is the built-in extension's ForcePushMode: 1 is force with lease.
    push: (remote?: string, ref?: string, setUpstream?: boolean, force?: number) =>
      run(['push', '-q', ...(force === 1 ? ['--force-with-lease'] : []), ...(setUpstream ? ['-u'] : []), ...(remote ? [remote] : []), ...(ref ? [ref] : [])]),
  }
  return api as unknown as ManagedRepo['api']
}

export function createFixture(withHistory = true): Fixture {
  const root = mkdtempSync(join(tmpdir(), 'git-atlas-smoke-'))
  roots.push(root)
  const dir = join(root, 'work')
  const remote = join(root, 'origin.git')
  mkdirSync(dir)
  sh(root, ['init', '-q', '--bare', '-b', 'main', remote])
  sh(dir, ['init', '-q', '-b', 'main'])
  sh(dir, ['remote', 'add', 'origin', remote])
  const git = (...args: string[]) => sh(dir, args)
  const write = (path: string, text: string) => {
    mkdirSync(dirname(join(dir, path)), { recursive: true })
    writeFileSync(join(dir, path), text)
  }
  const commit = (path: string, text: string, message: string) => {
    write(path, text)
    git('add', '--', path)
    git('commit', '-q', '-m', message)
    return git('rev-parse', 'HEAD').trim()
  }
  const pushFromElsewhere = (path: string, text: string, message: string) => {
    const other = join(root, 'other')
    sh(root, ['clone', '-q', remote, other])
    writeFileSync(join(other, path), text)
    sh(other, ['add', '--', path])
    sh(other, ['commit', '-q', '-m', message])
    sh(other, ['push', '-q', 'origin', 'main'])
    rmSync(other, { recursive: true, force: true })
  }
  if (withHistory) {
    commit('README.md', '# Harbor\n', 'Initial commit')
    git('push', '-q', '-u', 'origin', 'main')
  }
  const repo: ManagedRepo = { id: dir, name: 'work', git: createGitRunner('git', dir, IDENTITY), api: fakeApi(dir) }
  return { root, dir, remote, repo, git, write, commit, pushFromElsewhere }
}

export interface Script {
  confirm?: boolean[]
  texts?: (string | undefined)[]
  picks?: number[]
}

// Runs one action as the webview would, with the prompts answered in order.
export function act(fx: Fixture, action: AtlasAction, script: Script = {}): Promise<ActionResult> {
  answers.confirm = [...(script.confirm ?? [])]
  answers.texts = [...(script.texts ?? [])]
  answers.picks = [...(script.picks ?? [])]
  return runAction({ repo: fx.repo }, action)
}

export function ok(result: ActionResult): void {
  assert.equal(result.ok, true, result.message ?? 'action failed')
}

export function stoppedOnConflicts(result: ActionResult): void {
  assert.equal(result.ok, false)
  assert.match(result.message ?? '', /stopped on conflicts/)
}

// Two branches that edit the same line, so merging or rebasing one onto the other conflicts.
export function conflictingBranches(fx: Fixture): { main: string; topic: string } {
  fx.commit('story.txt', 'one\n', 'Add story')
  fx.git('checkout', '-q', '-b', 'topic')
  const topic = fx.commit('story.txt', 'topic version\n', 'Change story on topic')
  fx.git('checkout', '-q', 'main')
  const main = fx.commit('story.txt', 'main version\n', 'Change story on main')
  return { main, topic }
}
