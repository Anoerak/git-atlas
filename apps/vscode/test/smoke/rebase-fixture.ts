import { join } from 'node:path'
import type { PlanStep, RebaseAction, RebaseOptions } from '../../src/core/model/rebase.ts'
import type { RebaseDefaults } from '../../src/host/git/read-rebase-source.ts'
import { act } from './harness.ts'
import type { Fixture } from './harness.ts'

export const DEFAULTS: RebaseDefaults = { autostash: true, backup: false, forcePushAllowed: false }
export const OPTIONS: RebaseOptions = { autostash: true, backup: false }
export const head = (fx: Fixture) => fx.git('rev-parse', 'HEAD').trim()
export const subjects = (fx: Fixture, range: string) => fx.git('log', '--format=%s', range).trim().split('\n')
export const step = (hash: string, action: RebaseAction = 'pick', message: string | null = null): PlanStep => ({ hash, action, message })
export const rebaseFolder = (fx: Fixture) => join(fx.dir, '.git', 'git-atlas-rebase')

// Three independent commits on `topic`, with `main` one commit ahead, so any order replays cleanly.
export function topic(fx: Fixture) {
  fx.git('checkout', '-q', '-b', 'topic')
  const c1 = fx.commit('a.txt', 'a\n', 'Add a')
  const c2 = fx.commit('b.txt', 'b\n', 'Add b')
  const c3 = fx.commit('c.txt', 'c\n', 'Add c')
  fx.git('checkout', '-q', 'main')
  fx.commit('m.txt', 'm\n', 'Main moves on')
  fx.git('checkout', '-q', 'topic')
  return { c1, c2, c3, onto: fx.git('rev-parse', 'main').trim() }
}

export const run = (fx: Fixture, onto: string, steps: PlanStep[], options: RebaseOptions = OPTIONS, at = head(fx)) =>
  act(fx, { kind: 'rebaseRun', onto, label: 'main', head: at, steps, options })
