import type { MenuItem } from './types.ts'

export type MenuLabel = string | Pick<MenuItem, 'label' | 'parts'>

export function branchLabel(before: string, branch: string, after: string): Pick<MenuItem, 'label' | 'parts'> {
  return { label: `${before}${branch}${after}`, parts: [before, branch, after] }
}

export function labelFields(label: MenuLabel): Pick<MenuItem, 'label' | 'parts'> {
  return typeof label === 'string' ? { label } : label
}
