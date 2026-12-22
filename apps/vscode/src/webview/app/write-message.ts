import { request } from '../rpc.ts'
import { showNotice } from './notices.ts'
import { modifierLabel } from './platform.ts'

// The text goes in as typing would, so the keyboard undo brings back what was there before.
export function insertMessage(box: HTMLTextAreaElement, text: string): void {
  const replaced = box.value.trim() !== ''
  box.focus()
  box.select()
  if (!document.execCommand('insertText', false, text)) box.value = text
  if (replaced) showNotice('info', `Replaced your message. ${modifierLabel}Z brings it back.`)
}

// Asks the host for a message; a problem is shown as a notice and the answer is null, as it is when the user declined.
export async function requestMessage(repo: string, amend: boolean): Promise<string | null> {
  try {
    const result = await request('commitMessage', { repo, amend })
    if (result.error) showNotice('error', result.error)
    return result.text
  } catch (error) {
    showNotice('error', error instanceof Error ? error.message : String(error))
    return null
  }
}
