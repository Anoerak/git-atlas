import type { PlanStep } from '../model/rebase.ts'
import { melts } from './groups.ts'

export interface TodoFile {
  name: string
  text: string
}

export interface Todo {
  text: string
  // The messages the todo reads back, written next to it before the rebase starts.
  files: TodoFile[]
}

export interface TodoOptions {
  // The folder the message files are written to and the git program that amends with them.
  dir: string
  git: string
}

// A path inside single quotes for the shell git runs `exec` lines with; Windows paths use slashes there too.
export const shellQuote = (path: string): string => `'${path.replaceAll('\\', '/').replaceAll("'", `'\\''`)}'`

// The todo list for `git rebase -i`. Messages the user wrote are set with an amend after the commit they belong to, so no
// editor ever opens; a group with such a message melts its members with `fixup` and lets the amend decide the text.
export function buildTodo(steps: readonly PlanStep[], options: TodoOptions): Todo {
  const lines: string[] = []
  const files: TodoFile[] = []
  let open: PlanStep | null = null

  const close = (): void => {
    if (!open?.message) return
    const name = `message-${files.length + 1}.txt`
    files.push({ name, text: `${open.message.trimEnd()}\n` })
    lines.push(`exec ${shellQuote(options.git)} commit --amend --allow-empty -F ${shellQuote(`${options.dir}/${name}`)}`)
  }

  for (const step of steps) {
    if (step.action === 'drop') {
      lines.push(`drop ${step.hash}`)
    } else if (melts(step.action) && open) {
      lines.push(`${open.message ? 'fixup' : step.action} ${step.hash}`)
    } else {
      close()
      open = step
      lines.push(`${step.action === 'edit' ? 'edit' : 'pick'} ${step.hash}`)
    }
  }
  close()
  return { text: `${lines.join('\n')}\n`, files }
}
