import * as vscode from 'vscode'
import type { FullScreen } from './full-screen.ts'

export const STATUS_BAR_SETTING = 'gitAtlas.statusBar.enabled'
export const TOGGLE_FULL_SCREEN = 'gitAtlas.toggleFullScreen'

const enabled = (): boolean => vscode.workspace.getConfiguration('gitAtlas').get<boolean>('statusBar.enabled', true)

// One item at the left of the status bar, next to the Git branch: it opens the graph full screen and leaves it again.
export function createStatusBar(fullScreen: FullScreen): vscode.Disposable {
  const item = vscode.window.createStatusBarItem('gitAtlas.fullScreen', vscode.StatusBarAlignment.Left, 0)
  item.name = 'Git Atlas'
  item.command = TOGGLE_FULL_SCREEN

  const render = () => {
    item.text = fullScreen.active ? '$(screen-normal) Git Atlas' : '$(screen-full) Git Atlas'
    item.tooltip = fullScreen.active ? 'Leave full screen and bring the side bars back' : 'Open Git Atlas full screen'
  }
  const show = () => (enabled() ? item.show() : item.hide())
  render()
  show()

  return vscode.Disposable.from(
    item,
    fullScreen.onDidChange(render),
    vscode.workspace.onDidChangeConfiguration((change) => change.affectsConfiguration(STATUS_BAR_SETTING) && show()),
  )
}
