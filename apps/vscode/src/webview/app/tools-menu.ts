import { toolsMenu } from '../../core/menu/tools-menu.ts'
import { showMenu } from '../render/context-menu.ts'
import { runMenuCommand } from './menu-commands.ts'

const GAP = 4

export function showToolsMenu(button: HTMLElement): void {
  const box = button.getBoundingClientRect()
  showMenu(toolsMenu(), box.left, box.bottom + GAP, runMenuCommand)
}
