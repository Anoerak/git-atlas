import type { ListRow } from '../../core/graph/list-rows.ts'
import { badgeMenu } from '../../core/menu/badge-menu.ts'
import { commitMenu } from '../../core/menu/commit-menu.ts'
import type { CommitFacts } from '../../core/menu/commit-menu.ts'
import type { MenuContext } from '../../core/menu/types.ts'
import { shortHash } from '../../core/model/commit.ts'
import { commitCard } from '../app/cards.ts'
import { selectCommit } from '../app/loader.ts'
import { runMenuCommand } from '../app/menu-commands.ts'
import { isPinned } from '../app/pins-flow.ts'
import { modifierLabel } from '../app/platform.ts'
import { state } from '../state/store.ts'
import { showMenu } from './context-menu.ts'

const FACTS_BUDGET_MS = 250

export function menuContext(): MenuContext {
  return {
    headName: state.graph?.headName ?? null,
    headHash: state.graph?.headHash ?? null,
    pendingCompare: state.pendingCompare,
    localBranches: (state.refs?.branches ?? []).map((branch) => branch.name),
  }
}

const tipsAt = (hash: string): string[] => (state.refs?.branches ?? []).filter((branch) => branch.hash === hash).map((branch) => branch.name)

// What the menu needs to know about a commit; the branches that already have it come from the hover card, if it answers in time.
async function factsFor(hash: string): Promise<CommitFacts> {
  const facts: CommitFacts = { has: null, tips: tipsAt(hash), pinned: isPinned(hash) }
  const timeout = new Promise<null>((resolve) => setTimeout(() => resolve(null), FACTS_BUDGET_MS))
  const card = await Promise.race([commitCard(hash).catch(() => null), timeout])
  return card ? { ...facts, has: card.branches } : facts
}

export async function openRowMenu(event: MouseEvent, item: ListRow | undefined): Promise<void> {
  if (item?.type !== 'commit' || item.row.wip) return
  event.preventDefault()
  const { row } = item
  const { clientX, clientY } = event
  selectCommit(row.hash)
  const badgeElement = (event.target as Element).closest<HTMLElement>('[data-badge]')
  const badge = badgeElement ? row.badges[Number(badgeElement.dataset.badge)] : undefined
  const items = badge ? badgeMenu(badge, menuContext()) : commitMenu(row.hash, row.parents.length, menuContext(), modifierLabel, await factsFor(row.hash))
  showMenu(items, clientX, clientY, runMenuCommand, badge ? '' : `Commit ${shortHash(row.hash)}`)
}
