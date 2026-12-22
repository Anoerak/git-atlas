import type { MenuItem } from './types.ts'

// The Tools button in the toolbar: what to do about the repository as a whole, not about one commit.
export function toolsMenu(): MenuItem[] {
  return [
    { label: 'Undo last action...', command: { type: 'run', action: { kind: 'undo' } } },
    { label: 'Reflog...', command: { type: 'tool', tool: 'reflog' } },
    { label: 'Branch health...', command: { type: 'tool', tool: 'health' }, separator: true },
  ]
}
