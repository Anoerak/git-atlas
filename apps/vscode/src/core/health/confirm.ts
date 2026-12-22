import type { DeleteItem } from '../model/health.ts'

const LISTED = 8

export interface DeletePrompt {
  message: string
  detail: string
  label: string
}

const branches = (count: number): string => `${count} ${count === 1 ? 'branch' : 'branches'}`

function listed(names: string[]): string[] {
  const lines = names.slice(0, LISTED).map((name) => `- ${name}`)
  return names.length > LISTED ? [...lines, `- and ${names.length - LISTED} more`] : lines
}

// What to ask before deleting: a plain question when everything is merged, a stronger one when commits would be left behind.
export function deletePrompt(items: DeleteItem[], base: string | null): DeletePrompt {
  const remotes = [...new Set(items.flatMap((item) => (item.remote ? [item.remote] : [])))]
  const unmerged = items.filter((item) => item.unmerged)
  const where = remotes.length === 0 ? '' : ` from ${remotes.length === 1 ? remotes[0] : 'the remotes'}`
  const lines = [...listed(items.map((item) => item.name)), '']
  if (unmerged.length === 0) lines.push(base ? `Their commits are all in ${base}.` : 'Their commits are all in the main branch.')
  else {
    lines.push(`${branches(unmerged.length)} ${unmerged.length === 1 ? 'has' : 'have'} commits that ${base ?? 'the main branch'} does not have:`, ...listed(unmerged.map((item) => item.name)))
    lines.push('', remotes.length === 0 ? 'The commits stay in the reflog for a while, and `git branch <name> <hash>` brings a branch back.' : 'Those commits may be lost, because nothing else points to them.')
  }
  if (remotes.length > 0) lines.push('', 'This removes the branches on the remote for everyone.')
  return { message: `Delete ${branches(items.length)}${where}?`, detail: lines.join('\n'), label: unmerged.length > 0 ? 'Delete anyway' : 'Delete' }
}
