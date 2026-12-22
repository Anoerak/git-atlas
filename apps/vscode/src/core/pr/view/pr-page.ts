import { attentionText } from '../format/attention-text.ts'
import { formatAge } from '../format/age.ts'
import { prState } from '../format/pr-state.ts'
import type { PrState } from '../format/pr-state.ts'
import { checksText, reviewText } from '../format/pr-view-text.ts'
import { buildTooltip } from '../format/tooltip.ts'
import { sectionTitle } from '../format/section-title.ts'
import { summarizeAttention } from '../model/attention.ts'
import type { Attention } from '../model/attention.ts'
import { filterSections, groupPullRequests, summarizeCounts } from '../model/grouping.ts'
import type { Counts, SectionMap } from '../model/grouping.ts'
import type { GithubNotification } from '../model/notification.ts'
import { describePrView, isPrFiltering, matchesPrView, needsAttention } from '../model/pr-view.ts'
import type { PrView } from '../model/pr-view.ts'
import type { CheckCounts, ChecksState, MergeableState, PullRequest, ReviewState } from '../model/pull-request.ts'
import { repoLabels } from '../model/repo-label.ts'
import type { SectionId, Settings } from '../model/settings.ts'
import type { Notice, Snapshot } from '../model/snapshot.ts'

// Every pull request in its section, before any filter of the view.
export function groupFor(snapshot: Snapshot | undefined, settings: Settings, now: Date): SectionMap | undefined {
  return snapshot ? groupPullRequests(snapshot, { staleDays: settings.staleDays, ignoreBots: settings.ignoreBots, now }) : undefined
}

export type PrStatus = 'loading' | 'signedOut' | 'noRepos' | 'ready' | 'error'

// One pull request as the page draws it. The text that depends on the clock is built here, so the page only prints it.
export interface PrRow {
  id: string
  repo: string
  repoLabel: string
  number: number
  title: string
  url: string
  author: string
  branch: string
  isCrossRepository: boolean
  state: PrState
  checks: ChecksState
  checkCounts: CheckCounts | null
  review: ReviewState
  mergeable: MergeableState
  labels: string[]
  createdAt: string
  updatedAt: string
  needsAttention: boolean
  // The author is shown on the row, by the option and the section.
  showAuthor: boolean
  // The repository in Git Atlas when it is open here, so it can be checked out, compared and shown in the graph.
  repoId: string | null
  // How long ago it was updated and opened, as "5m", "3h" or "2d".
  age: string
  openedAge: string
  // The facts of the pull request as the hover text of its row.
  tooltip: string
}

export interface PrSection {
  id: SectionId
  title: string
  rows: PrRow[]
}

export interface PrFacet {
  value: string
  label: string
  count: number
}

export interface PrScopes {
  need: number
  mine: number
  drafts: number
  all: number
}

export interface PrPageData {
  status: PrStatus
  notice: Notice | null
  fetchedAt: string | null
  host: string
  sections: PrSection[]
  // Counted before the filters, so the navigation does not change while something is filtered.
  scopes: PrScopes
  repos: PrFacet[]
  attention: Attention
  attentionText: string | null
  counts: Counts
  view: PrView
  filterSummary: string | null
  facets: { checks: PrFacet[]; reviews: PrFacet[]; repos: PrFacet[]; authors: PrFacet[] }
  // Repositories the data is about; 0 asks the user to add one.
  repoCount: number
}

export interface PrPageInput {
  status: PrStatus
  notice: Notice | undefined
  snapshot: Snapshot | undefined
  settings: Settings
  view: PrView
  notifications: readonly GithubNotification[]
  repoCount: number
  // Lower-case slug of each repository that is open here, with its id in Git Atlas.
  localRepos: ReadonlyMap<string, string>
  now: Date
}

// A pull request is listed once, under the most specific section that holds it: "Waiting on others" is a part of "My pull requests".
const SPECIFIC_FIRST: readonly SectionId[] = ['waiting', 'drafts', 'old', 'review', 'mine']

function ownerOf(shown: SectionMap): ReadonlyMap<string, SectionId> {
  const owner = new Map<string, SectionId>()
  for (const id of SPECIFIC_FIRST) for (const pr of shown[id].prs) if (!owner.has(pr.url)) owner.set(pr.url, id)
  return owner
}

function toRow(pr: PullRequest, section: SectionId, input: PrPageInput, labels: ReadonlyMap<string, string>): PrRow {
  const showAuthor = input.settings.showAuthor === 'always' || (input.settings.showAuthor === 'review' && section === 'review')
  return {
    id: pr.url,
    repo: pr.repo,
    repoLabel: labels.get(pr.repo) ?? pr.repo,
    number: pr.number,
    title: pr.title,
    url: pr.url,
    author: pr.author,
    branch: pr.branch,
    isCrossRepository: pr.isCrossRepository,
    state: prState(pr),
    checks: pr.checks,
    checkCounts: pr.checkCounts ?? null,
    review: pr.review,
    mergeable: pr.mergeable,
    labels: pr.labels,
    createdAt: pr.createdAt,
    updatedAt: pr.updatedAt,
    needsAttention: needsAttention(pr),
    repoId: input.localRepos.get(pr.repo.toLowerCase()) ?? null,
    showAuthor,
    age: formatAge(pr.updatedAt, input.now),
    openedAge: formatAge(pr.createdAt, input.now),
    tooltip: buildTooltip(pr),
  }
}

function facet(values: readonly string[], chosen: readonly string[], name: (value: string) => string): PrFacet[] {
  const counts = new Map<string, number>()
  for (const value of values) counts.set(value, (counts.get(value) ?? 0) + 1)
  // A value that is chosen but no longer present stays listed, so it can be unchosen.
  for (const value of chosen) if (!counts.has(value)) counts.set(value, 0)
  return [...counts]
    .sort((left, right) => right[1] - left[1] || left[0].localeCompare(right[0]))
    .map(([value, count]) => ({ value, label: name(value), count }))
}

const unique = (prs: readonly PullRequest[]): PullRequest[] => [...new Map(prs.map((pr) => [pr.url, pr])).values()]

function everyPullRequest(sections: SectionMap): PullRequest[] {
  return unique((Object.values(sections) as { prs: PullRequest[] }[]).flatMap((section) => section.prs))
}

export function emptyAttention(): Attention {
  return { total: 0, reviewRequests: 0, needsAttention: 0, otherUnread: 0 }
}

export function buildPrPage(input: PrPageInput): PrPageData {
  const { settings, snapshot, view, now } = input
  const grouped = groupFor(snapshot, settings, now)
  const shown = grouped && isPrFiltering(view) ? filterSections(grouped, (pr) => matchesPrView(pr, view)) : grouped
  const base = {
    status: input.status,
    notice: input.notice ?? null,
    fetchedAt: snapshot?.fetchedAt ?? null,
    host: snapshot?.host ?? '',
    view,
    filterSummary: describePrView(view) ?? null,
    repoCount: input.repoCount,
  }
  if (!grouped || !shown) {
    return { ...base, sections: [], scopes: { need: 0, mine: 0, drafts: 0, all: 0 }, repos: [], attention: emptyAttention(), attentionText: null, counts: { mine: 0, failing: 0, review: 0 }, facets: { checks: [], reviews: [], repos: [], authors: [] } }
  }

  const all = everyPullRequest(grouped)
  const labels = repoLabels(all.map((pr) => pr.repo))
  const attention = summarizeAttention(grouped, input.notifications)
  const owner = ownerOf(shown)
  const sections = settings.sections.map((id): PrSection => ({
    id,
    title: sectionTitle(id, settings.staleDays),
    rows: shown[id].prs.filter((pr) => owner.get(pr.url) === id).map((pr) => toRow(pr, id, input, labels)),
  }))
  const repoCounts = new Map<string, number>()
  for (const pr of all) repoCounts.set(pr.repo, (repoCounts.get(pr.repo) ?? 0) + 1)

  return {
    ...base,
    sections,
    scopes: {
      need: attention.reviewRequests + attention.needsAttention,
      // Waiting on others is a part of the active ones, so it adds nothing.
      mine: grouped.mine.prs.length + grouped.old.prs.length,
      drafts: grouped.drafts.prs.length,
      all: all.length,
    },
    repos: [...repoCounts].map(([repo, count]) => ({ value: repo, label: labels.get(repo) ?? repo, count })).sort((a, b) => a.label.localeCompare(b.label, undefined, { sensitivity: 'base' })),
    attention,
    attentionText: attentionText(attention) ?? null,
    counts: summarizeCounts(grouped),
    facets: {
      checks: facet(all.map((pr) => pr.checks), view.checks, checksText),
      reviews: facet(all.map((pr) => pr.review), view.reviews, reviewText),
      repos: facet(all.map((pr) => pr.repo), view.repos, (repo) => labels.get(repo) ?? repo),
      authors: facet(all.map((pr) => pr.author), view.authors, (author) => author),
    },
  }
}
