import type { MenuItem } from '../../menu/types.ts'
import type { PrRow } from './pr-page.ts'

// The right-click menu of one pull request. What needs the repository to be open here is greyed out when it is not.
export function prRowMenu(row: PrRow): MenuItem[] {
  const here = row.repoId !== null
  const reference = `${row.repo}#${row.number}`
  return [
    { label: 'Open conversation', command: { type: 'pr-page', id: row.id } },
    { label: 'Open pull request', hint: '↵', command: { type: 'pr-run', action: { kind: 'open', repo: row.repo, number: row.number, url: row.url } } },
    { label: 'Open on GitHub', hint: '⌘↵', command: { type: 'pr-run', action: { kind: 'browser', url: row.url } } },
    { label: 'Show in graph', separator: true, disabled: !here, command: { type: 'pr-graph', id: row.id } },
    {
      label: `Check out ${row.branch}`,
      parts: ['Check out ', row.branch, ''],
      disabled: !here || row.isCrossRepository,
      command: { type: 'pr-run', action: { kind: 'checkout', repo: row.repo, branch: row.branch, fork: row.isCrossRepository } },
    },
    { label: 'Compare with the main branch', disabled: !here || row.isCrossRepository, command: { type: 'pr-compare', id: row.id } },
    { label: 'Copy link', separator: true, command: { type: 'copy', text: row.url } },
    { label: 'Copy reference', hint: reference, command: { type: 'copy', text: reference } },
    { label: 'Copy branch name', disabled: row.branch === '', command: { type: 'copy', text: row.branch } },
    { label: 'Only this repository', separator: true, command: { type: 'pr-only', facet: 'repos', value: row.repo } },
    { label: 'Only this author', command: { type: 'pr-only', facet: 'authors', value: row.author } },
  ]
}
