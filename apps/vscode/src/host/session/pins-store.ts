import type * as vscode from 'vscode'
import type { Pin } from '../../core/model/pin.ts'

const KEY = 'gitAtlas.pins'

type PinMap = Record<string, Pin[]>

// Commits the user set aside, per repository, kept in the workspace state and never written to git.
export class PinsStore {
  private readonly state: vscode.Memento

  constructor(state: vscode.Memento) {
    this.state = state
  }

  get(repo: string): Pin[] {
    return this.state.get<PinMap>(KEY, {})[repo] ?? []
  }

  // Pins a commit with a note, or removes the pin when the note is null; the newest pin comes first.
  async set(repo: string, hash: string, subject: string, note: string | null): Promise<Pin[]> {
    const all = this.state.get<PinMap>(KEY, {})
    const others = this.get(repo).filter((pin) => pin.hash !== hash)
    const existing = this.get(repo).find((pin) => pin.hash === hash)
    // Strictly later than the newest pin, so two pins made in one millisecond keep their order.
    const time = existing?.time ?? Math.max(Date.now(), (others[0]?.time ?? 0) + 1)
    const next = note === null ? others : [{ hash, subject, note, time }, ...others].sort((a, b) => b.time - a.time)
    await this.state.update(KEY, { ...all, [repo]: next })
    return next
  }
}
