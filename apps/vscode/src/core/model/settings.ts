import { DEFAULT_SECTION_ORDER } from '../pr/model/settings.ts'
import type { SectionId, ShowAuthor } from '../pr/model/settings.ts'
import { NEWS_KINDS } from '../pr/model/news.ts'
import type { NewsKind } from '../pr/model/news.ts'

export type DateStyle = 'relative' | 'absolute'
export type GraphColumn = 'author' | 'date' | 'hash'

export const GRAPH_COLUMNS: readonly GraphColumn[] = ['author', 'date', 'hash']
export const GRAVATAR_BASE = 'https://gravatar.com/avatar/'

// Everything the settings panel edits. The Git ones (fetchOnPull to autofetchPeriod) belong to the built-in Git extension,
// which is the one that applies them when Git Atlas pulls or fetches.
export interface AtlasSettings {
  pageSize: number
  dates: DateStyle
  columns: GraphColumn[]
  gravatar: boolean
  // A card with details when the pointer rests on a commit or a branch, after `hoverDelay` milliseconds.
  hoverCards: boolean
  hoverDelay: number
  statusBar: boolean
  fetchOnPull: boolean
  autoStash: boolean
  pullTags: boolean
  autofetch: boolean
  autofetchPeriod: number
  copilotMessages: boolean
  copilotConfirm: boolean
  // The family of the Copilot model; empty uses the first one Copilot offers.
  copilotModel: string
  // The interactive rebase puts uncommitted changes away first, and can keep a copy of the branch as it was.
  rebaseAutostash: boolean
  rebaseBackup: boolean
  // git.allowForcePush: the built-in Git extension pushes a rebased branch only when it is on.
  allowForcePush: boolean
  // Pull requests: which repositories, how often, what is shown. Read by the code in core/pr.
  prRepos: string[]
  prExclude: string[]
  prOrgs: string[]
  prAutoDetect: boolean
  prAllRemotes: boolean
  // Empty uses the GitHub Enterprise address of VS Code's sign-in when there is one, otherwise github.com.
  prHost: string
  prSections: SectionId[]
  prStale: number
  // Minutes between refreshes, 0 turns the polling off.
  prRefresh: number
  prAuthor: ShowAuthor
  prStatusBar: boolean
  prBots: boolean
  inboxEnabled: boolean
  // A popup in the corner of the window when something new needs the user, for the events in `toastEvents`.
  toasts: boolean
  toastEvents: NewsKind[]
}

export const DEFAULT_SETTINGS: AtlasSettings = {
  pageSize: 500,
  dates: 'relative',
  columns: [...GRAPH_COLUMNS],
  gravatar: true,
  hoverCards: true,
  hoverDelay: 500,
  statusBar: true,
  fetchOnPull: false,
  autoStash: false,
  pullTags: true,
  autofetch: false,
  autofetchPeriod: 180,
  copilotMessages: true,
  copilotConfirm: true,
  copilotModel: '',
  rebaseAutostash: true,
  rebaseBackup: false,
  allowForcePush: false,
  prRepos: [],
  prExclude: [],
  prOrgs: [],
  prAutoDetect: true,
  prAllRemotes: false,
  prHost: '',
  prSections: [...DEFAULT_SECTION_ORDER],
  prStale: 30,
  prRefresh: 5,
  prAuthor: 'review',
  prStatusBar: true,
  prBots: false,
  inboxEnabled: true,
  toasts: false,
  toastEvents: [...NEWS_KINDS],
}

export type SettingKey = keyof AtlasSettings

export type SettingChange = { [K in SettingKey]: { key: K; value: AtlasSettings[K] } }[SettingKey]

export const avatarBaseOf = (settings: AtlasSettings): string | null => (settings.gravatar ? GRAVATAR_BASE : null)

// The columns that are switched off, as the space separated list the page keeps on its root element.
export const hiddenColumns = (columns: readonly GraphColumn[]): string => GRAPH_COLUMNS.filter((column) => !columns.includes(column)).join(' ')
