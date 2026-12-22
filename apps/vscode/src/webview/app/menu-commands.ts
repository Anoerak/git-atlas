import { shortHash } from '../../core/model/commit.ts'
import type { MenuCommand } from '../../core/menu/types.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { copyText } from './copy.ts'
import { openCompare } from './compare-flow.ts'
import { openMergeDialog } from './merge-flow.ts'
import { openMoveDialog } from './move-flow.ts'
import { openNotesDialog } from './notes-flow.ts'
import { showNotice } from './notices.ts'
import { perform } from './perform.ts'
import { openPickDialog } from './pick-flow.ts'
import { changePrView, prAction } from './pr-flow.ts'
import { compareWithBase, showInGraph } from './pr-graph.ts'
import { openRowPage } from './pr-page-flow.ts'
import { setPinned } from './pins-flow.ts'
import { openTool } from './tools.ts'
import { openWhereDialog } from './where-flow.ts'

export function runMenuCommand(command: MenuCommand): void {
  if (command.type === 'run') {
    const { action } = command
    // A merge from a menu is previewed in the dialog first; the dialog then runs it with the chosen mode.
    if (action.kind === 'merge' && !action.mode) void openMergeDialog(action.ref)
    else void perform(action)
  } else if (command.type === 'compare') openCompare(command.base, command.target, command.mode)
  else if (command.type === 'release-notes') openNotesDialog(command.from, command.to)
  else if (command.type === 'tool') openTool(command.tool)
  else if (command.type === 'where') void openWhereDialog(command.hash)
  else if (command.type === 'pick-onto') void openPickDialog(command.hash, command.target)
  else if (command.type === 'move-branch') void openMoveDialog(command.branch, command.hash)
  else if (command.type === 'pin') void setPinned(command.hash, command.pinned)
  else if (command.type === 'rebase-editor') {
    if (state.repo) void request('openRebase', { repo: state.repo, onto: command.onto })
  }
  else if (command.type === 'pr-run') void prAction(command.action)
  else if (command.type === 'pr-page') openRowPage(command.id)
  else if (command.type === 'pr-graph') void showInGraph(command.id)
  else if (command.type === 'pr-compare') void compareWithBase(command.id)
  else if (command.type === 'pr-only') void changePrView(command.facet === 'repos' ? { repos: [command.value] } : { authors: [command.value] })
  else if (command.type === 'copy') void copyText(command.text)
  else {
    update({ pendingCompare: command.ref })
    showNotice('info', `${shortHash(command.ref)} is selected. Choose Compare on another commit.`)
  }
}
