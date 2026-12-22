import type { RebaseAction } from '../model/rebase.ts'

export interface ActionInfo {
  action: RebaseAction
  label: string
  hint: string
  key: string
  icon: string
}

// In the order the picker lists them; Drop sits apart at the end.
export const ACTION_LIST: readonly ActionInfo[] = [
  { action: 'pick', label: 'Pick', hint: 'Keep the commit as it is', key: 'P', icon: 'commit' },
  { action: 'reword', label: 'Reword', hint: 'Keep the changes, write a new message', key: 'R', icon: 'edit' },
  { action: 'edit', label: 'Edit', hint: 'Stop here so you can amend the commit', key: 'E', icon: 'file' },
  { action: 'squash', label: 'Squash', hint: 'Meld into the commit below and combine both messages', key: 'S', icon: 'merge' },
  { action: 'fixup', label: 'Fixup', hint: 'Meld into the commit below and keep its message', key: 'F', icon: 'merge' },
  { action: 'drop', label: 'Drop', hint: 'Remove the commit and its changes', key: 'D', icon: 'trash' },
]

export const actionInfo = (action: RebaseAction): ActionInfo => ACTION_LIST.find((item) => item.action === action)!

export const actionForKey = (key: string): RebaseAction | null => ACTION_LIST.find((item) => item.key === key.toUpperCase())?.action ?? null
