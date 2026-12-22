import type * as vscode from 'vscode'
import { DEFAULT_PREFS } from '../../core/model/repo.ts'
import type { Prefs } from '../../core/model/repo.ts'

const KEY = 'gitAtlas.prefs'

export class PrefsStore {
  private readonly state: vscode.Memento
  // True until the repository to open with has been applied or the user picked another one, so it only decides at the start.
  private startPending = true

  constructor(state: vscode.Memento) {
    this.state = state
  }

  get(): Prefs {
    const saved = this.state.get<Partial<Prefs>>(KEY)
    return { ...DEFAULT_PREFS, ...saved, filter: { ...DEFAULT_PREFS.filter, ...saved?.filter } }
  }

  async set(prefs: Prefs): Promise<void> {
    await this.state.update(KEY, prefs)
  }

  // The view preferences from the page. The repository fields belong to the host, so a page holding an older copy cannot undo a pick.
  async setView(prefs: Prefs): Promise<void> {
    const { repo, startRepo } = this.get()
    await this.set({ ...prefs, repo, startRepo })
  }

  // The repository the user switched to; it is what the next start opens, unless a start repository is chosen.
  async choose(repo: string): Promise<void> {
    this.startPending = false
    await this.setRepo(repo)
  }

  async setStart(startRepo: string | null): Promise<void> {
    this.startPending = false
    await this.set({ ...this.get(), startRepo })
  }

  // Makes the chosen start repository the current one, once, as soon as it is open. Repositories are found one after the other
  // while VS Code starts, so this is tried again on every change of the list until it applies.
  async applyStart(isOpen: (repo: string) => boolean): Promise<void> {
    if (!this.startPending) return
    const { startRepo } = this.get()
    if (!startRepo) {
      this.startPending = false
      return
    }
    if (!isOpen(startRepo)) return
    this.startPending = false
    await this.setRepo(startRepo)
  }

  // View preferences back to their defaults; the repository and the branches picked for the graph stay.
  async reset(): Promise<Prefs> {
    const { repo, filter } = this.get()
    const next = { ...DEFAULT_PREFS, filter: { ...DEFAULT_PREFS.filter, branches: filter.branches }, repo }
    await this.set(next)
    return next
  }

  private async setRepo(repo: string | null): Promise<void> {
    await this.set({ ...this.get(), repo })
  }
}
