import type { CompareData, CompareMode } from '../../core/model/compare.ts'
import type { MergePreviewData } from '../../core/model/merge.ts'
import type { NotesData, NotesOptions } from '../../core/model/notes.ts'
import type { HealthFilter } from '../../core/health/filter.ts'
import type { HealthBranch, HealthData } from '../../core/model/health.ts'
import type { MovePlan } from '../../core/model/move.ts'
import type { PickPlan } from '../../core/model/pick.ts'
import type { Pin } from '../../core/model/pin.ts'
import type { ReflogData } from '../../core/model/reflog.ts'
import type { WhereData } from '../../core/tree/where.ts'
import type { DateRange, SearchMode, SearchQuery, SearchResult } from '../../core/model/search.ts'
import type { GraphData } from '../../core/model/graph.ts'
import { DEFAULT_SETTINGS } from '../../core/model/settings.ts'
import type { AtlasSettings, DateStyle } from '../../core/model/settings.ts'
import { DEFAULT_PREFS } from '../../core/model/repo.ts'
import type { Prefs, RepoInfo } from '../../core/model/repo.ts'
import type { RefsData } from '../../core/model/ref.ts'
import type { StatusData } from '../../core/model/status.ts'
import type { CommitView, PageName } from '../../core/protocol/messages.ts'
import { emptyPrData } from '../../core/pr/view/empty-data.ts'
import type { PrData } from '../../core/pr/view/pr-data.ts'
import { DEFAULT_PR_SORT } from '../../core/pr/view/pr-sort.ts'
import type { PrSort } from '../../core/pr/view/pr-sort.ts'
import type { PrScope } from '../../core/pr/view/pr-scope.ts'
import { emptyPrPage } from './pr-page-state.ts'
import type { PrDetailState, PrOpen, PrPageState } from './pr-page-state.ts'

export type View = 'graph' | 'changes' | 'compare'
export type Mode = 'sidebar' | 'wide'

export interface Notice {
  kind: 'info' | 'error'
  text: string
  // The full text git printed is in the Git Atlas output.
  output?: boolean
}

export interface SearchState {
  open: boolean
  text: string
  mode: SearchMode
  matchCase: boolean
  regex: boolean
  author: string | null
  range: DateRange
  path: string | null
  // The query that produced `result`, so marks follow what was searched and not what is being typed.
  ran: SearchQuery | null
  result: SearchResult | null
  loading: boolean
}

export interface MergeDialogState {
  target: string
  // The checked-out branch the merge would go into.
  into: string
  preview: MergePreviewData | null
  error: string | null
  mode: 'ff' | 'no-ff'
}

export type NotesTab = 'markdown' | 'preview'

export interface NotesDialogState {
  from: string
  to: string
  data: NotesData | null
  error: string | null
  options: NotesOptions
  tab: NotesTab
}

export interface ReflogDialogState {
  data: ReflogData | null
  error: string | null
}

export interface HealthDialogState {
  data: HealthData | null
  error: string | null
  kind: HealthBranch['kind']
  filter: HealthFilter
  query: string
  // Full names of the ticked branches.
  selected: string[]
  // The ref the user chose to compare with; null uses the one Git Atlas finds.
  base: string | null
}

export interface WhereDialogState {
  hash: string
  data: WhereData | null
  error: string | null
}

export interface PickDialogState {
  hash: string
  target: string
  plan: PickPlan | null
  error: string | null
  // Check the branch out when it is done, instead of staying where you are.
  checkout: boolean
  // Add the original hash to the message, as `git cherry-pick -x` does.
  record: boolean
}

export interface MoveDialogState {
  branch: string
  hash: string
  plan: MovePlan | null
  error: string | null
}

// A branch whose commits the list lights up while the rest is dimmed; `kept` stays until Esc.
export interface FocusState {
  label: string
  hashes: ReadonlySet<string>
  kept: boolean
}

export interface CompareState {
  base: string | null
  target: string | null
  mode: CompareMode
  data: CompareData | null
  loading: boolean
  // What merging the compared branch into the base would do; null while unknown or in working tree mode.
  preview: MergePreviewData | null
}

export interface AppState {
  mode: Mode
  // Git (the graph and its tools), the pull requests or the inbox.
  page: PageName
  view: View
  repos: RepoInfo[]
  repo: string | null
  prefs: Prefs
  settings: AtlasSettings
  // Taken from the settings, so the lists that draw avatars and dates are rebuilt only when one of those two changes.
  avatarBase: string | null
  dates: DateStyle
  limit: number
  ready: boolean
  // Width of the page in pixels; the refs navigator folds below the width in the preferences.
  width: number
  settingsOpen: boolean
  graph: GraphData | null
  refs: RefsData | null
  status: StatusData | null
  selected: string | null
  commit: CommitView | null
  selectedFile: string | null
  pendingCompare: string | null
  collapsed: string[]
  // Folded folders of the file trees, as scope|path keys.
  collapsedDirs: string[]
  compare: CompareState
  search: SearchState
  mergeDialog: MergeDialogState | null
  notesDialog: NotesDialogState | null
  reflogDialog: ReflogDialogState | null
  healthDialog: HealthDialogState | null
  whereDialog: WhereDialogState | null
  pickDialog: PickDialogState | null
  moveDialog: MoveDialogState | null
  // Commits the user set aside in this repository, newest first.
  pins: Pin[]
  focus: FocusState | null
  // Runs of plain commits the user opened, by the hash of their first commit.
  expandedRuns: string[]
  notice: Notice | null
  fetchedAt: number | null
  busy: boolean
  // The pull request and inbox pages: what the host sent, and how the user is looking at it.
  pr: PrData
  prScope: PrScope
  prText: string
  prSort: PrSort
  // The id of the selected pull request (its URL) or notification.
  prSelected: string | null
  inboxSelected: string | null
  // The page of one pull request (conversation, files, checks) when it is open, and what was read for it.
  prOpen: PrOpen | null
  prPage: PrPageState
  prDetail: PrDetailState | null
}

export function initialState(): AppState {
  return {
    mode: 'sidebar',
    page: 'git',
    view: 'graph',
    repos: [],
    repo: null,
    prefs: DEFAULT_PREFS,
    settings: DEFAULT_SETTINGS,
    avatarBase: null,
    dates: 'relative',
    limit: DEFAULT_SETTINGS.pageSize,
    ready: false,
    width: 1200,
    settingsOpen: false,
    graph: null,
    refs: null,
    status: null,
    selected: null,
    commit: null,
    selectedFile: null,
    pendingCompare: null,
    collapsed: [],
    collapsedDirs: [],
    compare: { base: null, target: null, mode: 'merge-base', data: null, loading: false, preview: null },
    search: { open: false, text: '', mode: 'message', matchCase: false, regex: false, author: null, range: 'any', path: null, ran: null, result: null, loading: false },
    mergeDialog: null,
    notesDialog: null,
    reflogDialog: null,
    healthDialog: null,
    whereDialog: null,
    pickDialog: null,
    moveDialog: null,
    pins: [],
    focus: null,
    expandedRuns: [],
    notice: null,
    fetchedAt: null,
    busy: false,
    pr: emptyPrData(),
    prScope: 'need',
    prText: '',
    prSort: DEFAULT_PR_SORT,
    prSelected: null,
    inboxSelected: null,
    prOpen: null,
    prPage: emptyPrPage(),
    prDetail: null,
  }
}
