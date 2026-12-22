import { join } from 'node:path'
import * as vscode from 'vscode'
import { commitUrl } from '../../core/format/remote-url.ts'
import type { ActionResult } from '../../core/protocol/actions.ts'
import { DONE, failed, listRemotes } from './context.ts'
import type { ActionContext } from './context.ts'

export async function copyText(text: string): Promise<ActionResult> {
  await vscode.env.clipboard.writeText(text)
  return DONE
}

export async function copyCommitMessage(ctx: ActionContext, hash: string): Promise<ActionResult> {
  const message = await ctx.repo.git.run(['log', '-1', '--format=%B', hash, '--'])
  await vscode.env.clipboard.writeText(message.trim())
  return DONE
}

export async function openFile(ctx: ActionContext, path: string): Promise<ActionResult> {
  await vscode.window.showTextDocument(vscode.Uri.file(join(ctx.repo.id, path)), { preview: false })
  return DONE
}

export async function openCommitOnRemote(ctx: ActionContext, hash: string): Promise<ActionResult> {
  const remotes = await listRemotes(ctx)
  const name = remotes.includes('origin') ? 'origin' : remotes[0]
  if (!name) return failed('This repository has no remote.')
  const url = (await ctx.repo.git.probe(['remote', 'get-url', name]))?.trim()
  const target = url ? commitUrl(url, hash) : null
  if (!target) return failed(`Cannot build a web address from the URL of remote ${name}.`)
  await vscode.env.openExternal(vscode.Uri.parse(target))
  return DONE
}

export async function openMarkdown(text: string): Promise<ActionResult> {
  const document = await vscode.workspace.openTextDocument({ language: 'markdown', content: text })
  await vscode.window.showTextDocument(document, { preview: false })
  return DONE
}
