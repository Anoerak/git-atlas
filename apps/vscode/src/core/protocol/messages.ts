import type { CommitDetail } from '../model/commit.ts'
import type { CompareData, CompareMode } from '../model/compare.ts'
import type { MergePreviewData } from '../model/merge.ts'
import type { NotesData } from '../model/notes.ts'
import type { HealthData } from '../model/health.ts'
import type { ReflogData } from '../model/reflog.ts'
import type { SearchQuery, SearchResult } from '../model/search.ts'
import type { FileChange, StatusData } from '../model/status.ts'
import type { GraphData, GraphFilter } from '../model/graph.ts'
import type { FileView, Prefs, RepoInfo } from '../model/repo.ts'
import type { RefsData } from '../model/ref.ts'
import type { AtlasSettings, SettingChange } from '../model/settings.ts'
import type { MovePlan } from '../model/move.ts'
import type { PickPlan } from '../model/pick.ts'
import type { PlanStep, RebaseCheck, RebaseSource } from '../model/rebase.ts'
import type { Pin } from '../model/pin.ts'
import type { BranchCardData, CommitCardData } from '../model/tree.ts'
import type { WhereData } from '../tree/where.ts'
import type { ActionResult, AtlasAction } from './actions.ts'
import type { ToolName } from '../menu/types.ts'
import type { DiffContext } from './diff-context.ts'
import type { NotificationView } from '../pr/model/notification-view.ts'
import type { PrView } from '../pr/model/pr-view.ts'
import type { PrAction, PrData, PrResult } from '../pr/view/pr-data.ts'
import type { PullPageData, PullParts, PullPatchData } from '../pr/view/pull-data.ts'

export interface InitData {
  repos: RepoInfo[]
  repo: string | null
  prefs: Prefs
  settings: AtlasSettings
  pr: PrData
}

export interface CommitMessageResult {
  text: string | null
  error: string | null
}

export interface CommitView {
  detail: CommitDetail
  files: FileChange[]
  authorAvatar: string
}

export type PickRequest =
  | { kind: 'repo' }
  | { kind: 'branches'; selected: string[] }
  | { kind: 'ref'; title: string; exclude: string | null }
  // A line of text; an empty answer clears the value and null means the box was dismissed.
  | { kind: 'text'; prompt: string; value: string; placeHolder: string }
  // The repository to open with; an empty answer means the one used last, and null means the box was dismissed.
  | { kind: 'startRepo' }
  // The Copilot model family to write commit messages with; an empty answer means automatic, and null means the box was dismissed.
  | { kind: 'copilotModel' }

export interface RequestMap {
  init: { params: Record<string, never>; result: InitData }
  selectRepo: { params: { repo: string }; result: null }
  graph: { params: { repo: string; filter: GraphFilter; limit: number }; result: GraphData }
  refs: { params: { repo: string }; result: RefsData }
  status: { params: { repo: string }; result: StatusData }
  commit: { params: { repo: string; hash: string }; result: CommitView }
  compare: { params: { repo: string; base: string; target: string; mode: CompareMode }; result: CompareData }
  // The hover cards: a commit with the refs that reach it, and a branch with how it compares to the main branch.
  commitCard: { params: { repo: string; hash: string }; result: CommitCardData }
  branchCard: { params: { repo: string; name: string }; result: BranchCardData }
  // The story of a commit: where it was written, merged and released, from local history only.
  where: { params: { repo: string; hash: string }; result: WhereData }
  // What putting a commit on another branch, or moving a branch to a commit, would do; nothing changes.
  pickPlan: { params: { repo: string; hash: string; target: string }; result: PickPlan }
  movePlan: { params: { repo: string; branch: string; hash: string }; result: MovePlan }
  // The commits an interactive rebase onto `onto` would replay, with what the editor shows about each.
  // The page also gets the saved List or Tree choice for its files, since it has no preferences of its own.
  rebaseSource: { params: { repo: string; onto: string }; result: RebaseSource & { fileView: FileView } }
  // Tries the plan on a copy and says where it would stop; `onto` is the full hash of the base.
  rebaseCheck: { params: { repo: string; onto: string; steps: PlanStep[] }; result: RebaseCheck }
  // Opens the rebase editor in its own editor tab.
  openRebase: { params: { repo: string; onto: string }; result: null }
  // Closes the editor tab the request came from, after telling the user how the rebase went.
  closePage: { params: { message: string | null; level: 'info' | 'warning' }; result: null }
  pins: { params: { repo: string }; result: Pin[] }
  // Pins a commit with a note, or unpins it when the note is null; answers the pins of the repository.
  setPin: { params: { repo: string; hash: string; subject: string; note: string | null }; result: Pin[] }
  search: { params: { repo: string; query: SearchQuery }; result: SearchResult }
  // Where a commit sits in the graph order, so the graph can be loaded far enough to show it; -1 when it is not in the graph.
  locate: { params: { repo: string; filter: GraphFilter; hash: string }; result: number }
  mergePreview: { params: { repo: string; base: string; target: string }; result: MergePreviewData }
  releaseNotes: { params: { repo: string; from: string; to: string }; result: NotesData }
  reflog: { params: { repo: string }; result: ReflogData }
  // Every branch with how it compares to the main branch; `base` is the ref the user chose to compare with, or null for the detected one.
  health: { params: { repo: string; base: string | null }; result: HealthData }
  // A commit message written by Copilot from the staged changes; both fields are null when the user declined to send them.
  commitMessage: { params: { repo: string; amend: boolean }; result: CommitMessageResult }
  openDiff: { params: { repo: string; context: DiffContext }; result: null }
  pick: { params: { repo: string; request: PickRequest }; result: string | string[] | null }
  run: { params: { repo: string; action: AtlasAction }; result: ActionResult }
  // Opens the Git Atlas output, where the full text of the last failed command is kept.
  showOutput: { params: Record<string, never>; result: null }
  savePrefs: { params: { prefs: Prefs }; result: null }
  command: { params: { name: 'openInEditor' | 'openSettings' | 'toggleFullScreen' | 'openWalkthrough' }; result: null }
  settings: { params: Record<string, never>; result: AtlasSettings }
  setSetting: { params: { change: SettingChange }; result: null }
  // Puts the Git Atlas options and the view preferences back to their defaults after asking; null when the user declined.
  resetSettings: { params: Record<string, never>; result: Prefs | null }
  setStartRepo: { params: { repo: string | null }; result: null }
  // The pull requests and the inbox as the pages draw them.
  prData: { params: Record<string, never>; result: PrData }
  // How the user narrows the pull request list or the inbox; the pages get the new data in a `pr` event.
  setPrView: { params: { change: Partial<PrView> }; result: null }
  setInboxView: { params: { change: Partial<NotificationView> }; result: null }
  prRun: { params: { action: PrAction }; result: PrResult }
  prDetail: { params: { repo: string; number: number; parts: PullParts }; result: PullPageData }
  prPatches: { params: { repo: string; number: number }; result: PullPatchData }
}

export type RequestType = keyof RequestMap

export type RequestMessage = {
  [T in RequestType]: { id: number; type: T; params: RequestMap[T]['params'] }
}[RequestType]

export type ResponseMessage = { id: number; ok: true; result: unknown } | { id: number; ok: false; error: string }

export type PanelName = 'graph' | 'changes' | 'compare' | 'search'

// The pages of Git Atlas: the graph with its tools, the pull requests and the inbox.
export type PageName = 'git' | 'prs' | 'inbox'

export type EventMessage =
  | { event: 'changed'; repo: string }
  | { event: 'repos'; repos: RepoInfo[]; repo: string | null }
  | { event: 'panel'; panel: PanelName }
  | { event: 'dialog'; dialog: ToolName }
  | { event: 'settings'; settings: AtlasSettings }
  | { event: 'pr'; data: PrData }
  | { event: 'page'; page: PageName }

export function isResponse(message: unknown): message is ResponseMessage {
  return typeof message === 'object' && message !== null && 'id' in message && 'ok' in message
}

export function isEvent(message: unknown): message is EventMessage {
  return typeof message === 'object' && message !== null && 'event' in message
}
