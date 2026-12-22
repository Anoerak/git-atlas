import type { ToolName } from '../../core/menu/types.ts'
import { openHealthDialog } from './health-flow.ts'
import { openReflogDialog } from './reflog-flow.ts'

export function openTool(tool: ToolName): void {
  if (tool === 'reflog') void openReflogDialog()
  else void openHealthDialog()
}
