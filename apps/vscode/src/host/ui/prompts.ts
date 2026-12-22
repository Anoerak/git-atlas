import * as vscode from 'vscode'

export async function confirm(message: string, action: string, detail?: string): Promise<boolean> {
  const choice = await vscode.window.showWarningMessage(message, { modal: true, detail }, action)
  return choice === action
}

// A modal question with several answers; undefined when it was dismissed.
export function choose(message: string, detail: string, actions: string[]): Thenable<string | undefined> {
  return vscode.window.showInformationMessage(message, { modal: true, detail }, ...actions)
}

export interface TextOptions {
  prompt: string
  value?: string
  placeHolder?: string
  validate?: (value: string) => Promise<string | null> | string | null
}

export function askText(options: TextOptions): Thenable<string | undefined> {
  return vscode.window.showInputBox({
    prompt: options.prompt,
    value: options.value,
    placeHolder: options.placeHolder,
    validateInput: options.validate,
  })
}

export interface Choice<T> extends vscode.QuickPickItem {
  value: T
}

export async function pickOne<T>(items: Choice<T>[], placeHolder: string): Promise<T | undefined> {
  const picked = await vscode.window.showQuickPick(items, { placeHolder, matchOnDescription: true })
  return picked?.value
}
