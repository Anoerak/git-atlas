import * as vscode from 'vscode'
import { normalizePrView } from '../../core/pr/model/pr-view.ts'
import type { PrView } from '../../core/pr/model/pr-view.ts'

const VIEW_KEY = 'gitAtlas.pullRequests.view.v1'

// How the user chose to look at the pull request pane. Remembered between sessions.
export class PrViewStore implements vscode.Disposable {
  private readonly emitter = new vscode.EventEmitter<void>()
  readonly onDidChange = this.emitter.event

  private readonly memento: vscode.Memento
  private current: PrView

  constructor(memento: vscode.Memento) {
    this.memento = memento
    this.current = normalizePrView(memento.get(VIEW_KEY))
  }

  get view(): PrView {
    return this.current
  }

  set(change: Partial<PrView>): void {
    this.current = normalizePrView({ ...this.current, ...change })
    void this.memento.update(VIEW_KEY, this.current)
    this.emitter.fire()
  }

  dispose(): void {
    this.emitter.dispose()
  }
}
