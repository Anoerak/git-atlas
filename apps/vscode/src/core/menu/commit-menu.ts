import { shortHash } from '../model/commit.ts'
import type { AtlasAction } from '../protocol/actions.ts'
import { branchLabel, labelFields } from './branch-label.ts'
import type { MenuLabel } from './branch-label.ts'
import type { MenuContext, MenuItem } from './types.ts'

const run = (label: MenuLabel, action: AtlasAction, extra: Partial<MenuItem> = {}): MenuItem => ({ ...labelFields(label), command: { type: 'run', action }, ...extra })

function selectForCompare(hash: string, context: MenuContext): MenuItem {
  const pending = context.pendingCompare
  if (pending && pending !== hash) {
    return { label: `Compare with ${shortHash(pending)}`, command: { type: 'compare', base: pending, target: hash, mode: 'merge-base' } }
  }
  return { label: 'Select for compare', hint: '⌥ click', command: { type: 'select-compare', ref: hash } }
}

// What is known about one commit besides its hash; the branch lists are null until the page has asked the host.
export interface CommitFacts {
  // Local branches that already contain the commit.
  has: string[] | null
  // Local branches whose tip is the commit.
  tips: string[]
  pinned: boolean
}

export const NO_FACTS: CommitFacts = { has: null, tips: [], pinned: false }

function pickOnto(hash: string, context: MenuContext, facts: CommitFacts): MenuItem {
  const children = context.localBranches.map((branch): MenuItem => {
    const has = facts.has?.includes(branch) === true
    return { label: branch, hint: has ? 'already has it' : undefined, disabled: has, command: { type: 'pick-onto', hash, target: branch } }
  })
  return { label: 'Cherry-pick onto branch', disabled: children.length === 0, children }
}

function moveBranch(hash: string, context: MenuContext, facts: CommitFacts): MenuItem {
  const children = context.localBranches.filter((branch) => !facts.tips.includes(branch)).map((branch): MenuItem => ({ label: branch, command: { type: 'move-branch', branch, hash } }))
  return { label: 'Move branch here', disabled: children.length === 0, children }
}

export function commitMenu(hash: string, parentCount: number, context: MenuContext, modifier: string, facts: CommitFacts = NO_FACTS): MenuItem[] {
  const current = context.headName ?? 'HEAD'
  const isHead = hash === context.headHash
  const merge = parentCount > 1
  return [
    run('Checkout commit (detached)...', { kind: 'checkout', ref: hash, refKind: 'commit' }, { disabled: isHead }),
    run('Create branch here...', { kind: 'createBranch', from: hash }, { hint: 'B' }),
    run('Create tag here...', { kind: 'createTag', at: hash }, { hint: 'T' }),
    run(branchLabel('Merge into ', current, '...'), { kind: 'merge', ref: hash }, { separator: true, disabled: isHead || !context.headName }),
    run(branchLabel('Rebase ', current, ' onto this...'), { kind: 'rebase', onto: hash }, { disabled: isHead || !context.headName }),
    { ...branchLabel('Interactive rebase ', current, ' onto this...'), disabled: isHead || !context.headName, command: { type: 'rebase-editor', onto: hash } },
    run('Cherry-pick...', { kind: 'cherryPick', hash, merge }, { disabled: isHead }),
    run('Revert...', { kind: 'revert', hash, merge }),
    {
      ...branchLabel('Reset ', current, ' to here'),
      separator: true,
      disabled: !context.headName,
      children: [
        run('Soft: keep changes staged', { kind: 'reset', hash, mode: 'soft' }),
        run('Mixed: keep changes unstaged', { kind: 'reset', hash, mode: 'mixed' }),
        run('Hard: discard all changes', { kind: 'reset', hash, mode: 'hard' }, { danger: true }),
      ],
    },
    { label: 'Where did this go?', separator: true, command: { type: 'where', hash } },
    pickOnto(hash, context, facts),
    moveBranch(hash, context, facts),
    { label: facts.pinned ? 'Unpin commit' : 'Pin commit', hint: 'P', command: { type: 'pin', hash, pinned: !facts.pinned } },
    { label: 'Compare with HEAD', separator: true, disabled: isHead, command: { type: 'compare', base: 'HEAD', target: hash, mode: 'merge-base' } },
    { label: 'Compare with working tree', command: { type: 'compare', base: hash, target: 'HEAD', mode: 'working-tree' } },
    selectForCompare(hash, context),
    run('Copy commit hash', { kind: 'copy', text: hash }, { separator: true, hint: `${modifier}C` }),
    run('Copy message', { kind: 'copyMessage', hash }),
    run('Open on remote', { kind: 'openUrl', hash }),
  ]
}
