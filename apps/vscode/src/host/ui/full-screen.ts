import * as vscode from 'vscode'

const MAXIMIZE_AND_HIDE_SIDE_BARS = 'workbench.action.maximizeEditorHideSidebar'
const TOGGLE_MAXIMIZED_GROUP = 'workbench.action.toggleMaximizeEditorGroup'
const SHOW_SIDE_BAR = 'workbench.action.focusSideBar'
const SHOW_SECONDARY_SIDE_BAR = 'workbench.action.focusAuxiliaryBar'
const FOCUS_EDITOR = 'workbench.action.focusActiveEditorGroup'
// The tab has to be the active editor before the maximize command can see it; the command still needs a moment after that.
const SETTLE_MS = 100

export interface FullScreenEditor {
  open(): void
  whenActive(): Promise<void>
  onDidClose: vscode.Event<void>
}

// The graph as a big editor tab with both side bars hidden. VS Code does not tell extensions which side bars were
// open, so leaving shows both again.
export class FullScreen implements vscode.Disposable {
  private on = false
  private maximizedGroup = false
  private readonly editor: FullScreenEditor
  private readonly groupCount: () => number
  private readonly changed = new vscode.EventEmitter<boolean>()
  private readonly closeSubscription: vscode.Disposable
  readonly onDidChange = this.changed.event

  constructor(editor: FullScreenEditor, groupCount: () => number) {
    this.editor = editor
    this.groupCount = groupCount
    // Closing the tab ends full screen too.
    this.closeSubscription = editor.onDidClose(() => void this.leave())
  }

  get active(): boolean {
    return this.on
  }

  toggle(): Promise<void> {
    return this.on ? this.leave() : this.enter()
  }

  async enter(): Promise<void> {
    if (this.on) return
    this.editor.open()
    this.maximizedGroup = this.groupCount() > 1
    await this.editor.whenActive()
    await new Promise((resolve) => setTimeout(resolve, SETTLE_MS))
    await vscode.commands.executeCommand(MAXIMIZE_AND_HIDE_SIDE_BARS)
    this.set(true)
  }

  async leave(): Promise<void> {
    if (!this.on) return
    this.set(false)
    if (this.maximizedGroup) await vscode.commands.executeCommand(TOGGLE_MAXIMIZED_GROUP)
    await vscode.commands.executeCommand(SHOW_SIDE_BAR)
    await vscode.commands.executeCommand(SHOW_SECONDARY_SIDE_BAR)
    await vscode.commands.executeCommand(FOCUS_EDITOR)
  }

  dispose(): void {
    this.closeSubscription.dispose()
    this.changed.dispose()
  }

  private set(value: boolean): void {
    this.on = value
    this.changed.fire(value)
  }
}
