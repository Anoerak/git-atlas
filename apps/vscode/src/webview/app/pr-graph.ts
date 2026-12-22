import type { RefBadge, RefRecord } from '../../core/model/ref.ts'
import { request } from '../rpc.ts'
import { state } from '../state/store.ts'
import { openCompare } from './compare-flow.ts'
import { planFocus, setFocus } from './focus.ts'
import { refreshAll, resetForRepo } from './loader.ts'
import { showNotice } from './notices.ts'
import { findRow, setPage } from './pr-flow.ts'
import { revealCommit } from './reveal.ts'
import { setView } from './view.ts'

const DEFAULT_BASES = ['origin/main', 'origin/master', 'main', 'master']

// Moves Git Atlas to the repository of a pull request, when it is another one than the page shows.
async function enterRepo(repoId: string): Promise<void> {
  if (state.repo === repoId) return
  await request('selectRepo', { repo: repoId })
  resetForRepo(repoId)
  await refreshAll()
}

// The branch of a pull request as this repository has it: the local one, or the remote copy.
function refOfBranch(branch: string): RefRecord | undefined {
  const refs = state.refs
  if (!refs) return undefined
  return refs.branches.find((ref) => ref.name === branch) ?? refs.remotes.find((ref) => ref.name.slice(ref.name.indexOf('/') + 1) === branch)
}

export async function showInGraph(id: string): Promise<void> {
  const row = findRow(id)
  if (!row) return
  if (row.repoId === null) return showNotice('info', `${row.repo} is not open in VS Code, so it has no graph here.`)
  if (row.isCrossRepository) return showNotice('info', `${row.branch} lives in a fork, so it is not in this repository.`)
  await enterRepo(row.repoId)
  const ref = refOfBranch(row.branch)
  if (!ref) return showNotice('info', `${row.branch} is not in this repository yet. Fetch, or check it out first.`)
  setPage('git')
  setView('graph')
  await revealCommit(ref.hash)
  const badge: RefBadge = { label: ref.name, kind: ref.kind === 'remote' ? 'remote' : 'local', both: false, remote: ref.remote }
  const plan = planFocus(badge, ref.hash, true)
  if (plan) setFocus(plan.focus)
}

export async function compareWithBase(id: string): Promise<void> {
  const row = findRow(id)
  if (!row || row.repoId === null) return
  await enterRepo(row.repoId)
  const ref = refOfBranch(row.branch)
  const names = new Set([...(state.refs?.branches ?? []), ...(state.refs?.remotes ?? [])].map((item) => item.name))
  const base = DEFAULT_BASES.find((name) => names.has(name) && name !== ref?.name)
  if (!ref || !base) return showNotice('info', 'There is no main branch to compare with, or the branch is not in this repository yet.')
  setPage('git')
  openCompare(base, ref.name, 'merge-base')
}
