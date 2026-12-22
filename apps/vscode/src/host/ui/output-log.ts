import * as vscode from 'vscode'

let channel: vscode.OutputChannel | undefined

function output(): vscode.OutputChannel {
  channel ??= vscode.window.createOutputChannel('Git Atlas')
  return channel
}

// Keeps what git and its hooks printed, so a long hook report is readable after the notice is gone.
export function logOutput(title: string, text: string): void {
  const log = output()
  log.appendLine(`[${new Date().toLocaleTimeString()}] ${title}`)
  log.appendLine(text)
  log.appendLine('')
}

// One line of what a background feature did, for the times something does not show up.
export function logLine(message: string): void {
  output().appendLine(`[${new Date().toLocaleTimeString()}] ${message}`)
}

export function showOutput(): void {
  output().show(true)
}
