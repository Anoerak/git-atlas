import { AUTOFETCH_PERIOD, FOLD_BELOW, HOVER_DELAY, PAGE_SIZE, PR_REFRESH, PR_STALE, RUN_LENGTH } from './ranges.ts'
import type { Range } from './ranges.ts'

export type SettingRowId =
  | 'remotes'
  | 'tags'
  | 'stashes'
  | 'firstParent'
  | 'collapseRuns'
  | 'runLength'
  | 'separators'
  | 'fileView'
  | 'branchList'
  | 'foldBelow'
  | 'startRepo'
  | 'pageSize'
  | 'dates'
  | 'columns'
  | 'gravatar'
  | 'hoverCards'
  | 'hoverDelay'
  | 'fetchOnPull'
  | 'autoStash'
  | 'pullTags'
  | 'autofetch'
  | 'autofetchPeriod'
  | 'copilotMessages'
  | 'copilotConfirm'
  | 'copilotModel'
  | 'statusBar'
  | 'rebaseAutostash'
  | 'rebaseBackup'
  | 'allowForcePush'
  | 'prAutoDetect'
  | 'prAllRemotes'
  | 'prRepos'
  | 'prExclude'
  | 'prOrgs'
  | 'prHost'
  | 'prRefresh'
  | 'prStale'
  | 'prAuthor'
  | 'prBots'
  | 'prSections'
  | 'inboxEnabled'
  | 'prStatusBar'
  | 'toasts'
  | 'toastEvents'

export interface Choice {
  value: string
  label: string
}

export type Control =
  | { kind: 'switch' }
  | { kind: 'number'; range: Range; unit?: string }
  | { kind: 'segments'; options: Choice[] }
  | { kind: 'chips'; options: Choice[] }
  // A button that opens a quick pick of the open repositories.
  | { kind: 'repo' }
  // A button that opens a quick pick of the Copilot models.
  | { kind: 'model' }
  // A list of names that can each be removed, and a button that asks for one more.
  | { kind: 'tags'; empty: string }

export interface SettingRow {
  id: SettingRowId
  label: string
  hint?: string
  control: Control
  // Shown only in the editor tab or only in the side bar.
  only?: 'wide' | 'sidebar'
  // Shown only when more than one repository is open.
  needsSeveralRepos?: boolean
  // Dimmed and not editable until another row has this value.
  enabledWhen?: { row: SettingRowId; equals: unknown }
  // The control goes under the label, for a control too wide to sit beside it.
  stacked?: boolean
}

export interface SettingSection {
  title: string
  scope: string
  rows: SettingRow[]
}

// The links under the panel; each one is an action name the page already knows.
export interface FooterLink {
  label: string
  action: string
  only?: 'wide' | 'sidebar'
}

const SWITCH: Control = { kind: 'switch' }

export const SETTING_SECTIONS: SettingSection[] = [
  {
    title: 'View',
    scope: 'saved for this workspace',
    rows: [
      { id: 'remotes', label: 'Remote branches', control: SWITCH },
      { id: 'tags', label: 'Tags', control: SWITCH },
      { id: 'stashes', label: 'Stashes', control: SWITCH },
      { id: 'firstParent', label: 'First-parent only', hint: 'Hides commits that were merged in from other branches', control: SWITCH },
      { id: 'collapseRuns', label: 'Collapse plain commits', hint: 'Folds runs with no branch, tag or merge into one line', control: SWITCH },
      { id: 'runLength', label: 'Fold runs of', control: { kind: 'number', range: RUN_LENGTH, unit: 'or more' }, enabledWhen: { row: 'collapseRuns', equals: true } },
      { id: 'separators', label: 'Date headings', hint: 'Today, Yesterday, Last 7 days, then by month', control: SWITCH },
      {
        id: 'fileView',
        label: 'Changed files',
        hint: 'In commit details, Compare and Changes. A tree folds its folders.',
        control: {
          kind: 'segments',
          options: [
            { value: 'list', label: 'List' },
            { value: 'tree', label: 'Tree' },
          ],
        },
      },
      {
        id: 'branchList',
        label: 'Branch list',
        only: 'wide',
        control: {
          kind: 'segments',
          options: [
            { value: 'auto', label: 'Auto' },
            { value: 'shown', label: 'Shown' },
            { value: 'hidden', label: 'Hidden' },
          ],
        },
      },
      {
        id: 'foldBelow',
        label: 'Fold when narrower than',
        hint: 'Used when the branch list is Auto',
        only: 'wide',
        control: { kind: 'number', range: FOLD_BELOW, unit: 'px' },
        enabledWhen: { row: 'branchList', equals: 'auto' },
      },
      { id: 'startRepo', label: 'Open with', hint: 'The repository shown when VS Code starts', control: { kind: 'repo' }, needsSeveralRepos: true },
    ],
  },
  {
    title: 'Graph',
    scope: 'all workspaces',
    rows: [
      { id: 'pageSize', label: 'Commits per page', hint: `${PAGE_SIZE.min} to ${PAGE_SIZE.max}`, control: { kind: 'number', range: PAGE_SIZE } },
      {
        id: 'dates',
        label: 'Dates',
        control: {
          kind: 'segments',
          options: [
            { value: 'relative', label: 'Relative' },
            { value: 'absolute', label: 'Absolute' },
          ],
        },
      },
      {
        id: 'columns',
        label: 'Table columns',
        only: 'wide',
        stacked: true,
        control: {
          kind: 'chips',
          options: [
            { value: 'author', label: 'Author' },
            { value: 'date', label: 'Date' },
            { value: 'hash', label: 'Commit' },
          ],
        },
      },
      { id: 'hoverCards', label: 'Hover cards', hint: 'Details of a commit or a branch when the pointer rests on it', control: SWITCH },
      { id: 'hoverDelay', label: 'Card delay', control: { kind: 'number', range: HOVER_DELAY, unit: 'ms' }, enabledWhen: { row: 'hoverCards', equals: true } },
      { id: 'gravatar', label: 'Gravatar pictures', hint: 'Sends a hash of each author’s email to Gravatar. Initials when off.', control: SWITCH },
    ],
  },
  {
    title: 'Pull and fetch',
    scope: 'shared with Source Control',
    rows: [
      { id: 'fetchOnPull', label: 'Fetch before pull', control: SWITCH },
      { id: 'autoStash', label: 'Stash changes before pull', control: SWITCH },
      { id: 'pullTags', label: 'Pull tags', control: SWITCH },
      { id: 'allowForcePush', label: 'Allow force push', hint: 'Pushes a rebased branch with --force-with-lease', control: SWITCH },
      { id: 'autofetch', label: 'Fetch automatically', control: SWITCH },
      {
        id: 'autofetchPeriod',
        label: 'Fetch every',
        control: { kind: 'number', range: AUTOFETCH_PERIOD, unit: 's' },
        enabledWhen: { row: 'autofetch', equals: true },
      },
    ],
  },
  {
    title: 'Copilot',
    scope: 'all workspaces',
    rows: [
      { id: 'copilotMessages', label: 'Commit messages', hint: 'A button in the commit box writes the message from the staged changes', control: SWITCH },
      {
        id: 'copilotConfirm',
        label: 'Ask before sending',
        hint: 'Shows what leaves your computer before each request',
        control: SWITCH,
        enabledWhen: { row: 'copilotMessages', equals: true },
      },
      { id: 'copilotModel', label: 'Model', control: { kind: 'model' }, enabledWhen: { row: 'copilotMessages', equals: true } },
    ],
  },
  {
    title: 'Interactive rebase',
    scope: 'all workspaces',
    rows: [
      { id: 'rebaseAutostash', label: 'Stash changes first', hint: 'Puts uncommitted changes away and brings them back afterwards', control: SWITCH },
      { id: 'rebaseBackup', label: 'Keep a backup branch', hint: 'A copy of the branch as it was, named after it', control: SWITCH },
    ],
  },
  {
    title: 'Pull requests',
    scope: 'all workspaces',
    rows: [
      { id: 'prAutoDetect', label: 'Repositories from open folders', hint: 'Reads the git remotes of the repositories open here', control: SWITCH },
      { id: 'prAllRemotes', label: 'Include every remote', hint: 'Off: only origin', control: SWITCH, enabledWhen: { row: 'prAutoDetect', equals: true } },
      { id: 'prRepos', label: 'Also watch', hint: 'owner/name', control: { kind: 'tags', empty: 'No other repositories' }, stacked: true },
      { id: 'prExclude', label: 'Never show', hint: 'owner/name, or a pattern such as owner/*-archive', control: { kind: 'tags', empty: 'Nothing is hidden' }, stacked: true },
      { id: 'prOrgs', label: 'Organizations', hint: 'Every pull request you are involved in there, whatever its repository', control: { kind: 'tags', empty: 'None' }, stacked: true },
      {
        id: 'prHost',
        label: 'GitHub host',
        hint: 'Auto uses github-enterprise.uri when it is set',
        stacked: true,
        control: {
          kind: 'segments',
          options: [
            { value: 'auto', label: 'Auto' },
            { value: 'github.com', label: 'github.com' },
            { value: 'custom', label: 'Custom' },
          ],
        },
      },
      { id: 'prRefresh', label: 'Refresh every', hint: '0 turns it off', control: { kind: 'number', range: PR_REFRESH, unit: 'min' } },
      { id: 'prStale', label: 'Mark as stale after', control: { kind: 'number', range: PR_STALE, unit: 'days' } },
      {
        id: 'prAuthor',
        label: 'Show the author',
        control: {
          kind: 'segments',
          options: [
            { value: 'review', label: 'In reviews' },
            { value: 'always', label: 'Always' },
            { value: 'never', label: 'Never' },
          ],
        },
      },
      { id: 'prBots', label: 'Ignore bots', hint: 'Leaves their pull requests out of the review list', control: SWITCH },
      {
        id: 'prSections',
        label: 'Sections',
        stacked: true,
        control: {
          kind: 'chips',
          options: [
            { value: 'mine', label: 'Mine' },
            { value: 'review', label: 'Review' },
            { value: 'waiting', label: 'Waiting' },
            { value: 'drafts', label: 'Drafts' },
            { value: 'old', label: 'Old' },
          ],
        },
      },
    ],
  },
  { title: 'Inbox', scope: 'all workspaces', rows: [{ id: 'inboxEnabled', label: 'Show the inbox', hint: 'GitHub notifications, as on the web', control: SWITCH }] },
  {
    title: 'Alerts',
    scope: 'all workspaces',
    rows: [
      { id: 'prStatusBar', label: 'Count in the status bar', control: SWITCH },
      { id: 'toasts', label: 'Toasts for new things', hint: 'Off by default. The first look stays silent.', control: SWITCH },
      {
        id: 'toastEvents',
        label: 'Toast for',
        stacked: true,
        enabledWhen: { row: 'toasts', equals: true },
        control: {
          kind: 'chips',
          options: [
            { value: 'reviewRequested', label: 'Review requested' },
            { value: 'checksFailing', label: 'Checks failing' },
            { value: 'changesRequested', label: 'Changes requested' },
            { value: 'unreadNotification', label: 'Unread' },
          ],
        },
      },
    ],
  },
  { title: 'Window', scope: 'all workspaces', rows: [{ id: 'statusBar', label: 'Full screen button', hint: 'In the status bar, next to the Git branch', control: SWITCH }] },
]

export const FOOTER_LINKS: FooterLink[] = [
  { label: 'Open in editor tab', action: 'open-editor', only: 'sidebar' },
  { label: 'Full screen', action: 'full-screen' },
  { label: 'Refresh', action: 'refresh' },
  { label: 'Select repository…', action: 'pick-repo' },
  { label: 'Get started walkthrough', action: 'open-walkthrough' },
  { label: 'All settings in VS Code…', action: 'open-vscode-settings' },
]

export function visibleRows(section: SettingSection, wide: boolean, severalRepos: boolean): SettingRow[] {
  return section.rows.filter((row) => (row.only === undefined || (row.only === 'wide') === wide) && (!row.needsSeveralRepos || severalRepos))
}
