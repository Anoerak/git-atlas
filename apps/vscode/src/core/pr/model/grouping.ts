import type { PullRequest } from './pull-request.ts'
import { repoLabels } from './repo-label.ts'
import { SECTION_IDS } from './settings.ts'
import type { SectionId } from './settings.ts'

export interface RepoGroup {
  repo: string
  label: string
  prs: PullRequest[]
}

export interface Section {
  id: SectionId
  prs: PullRequest[]
  repos: RepoGroup[]
}

export type SectionMap = Record<SectionId, Section>

export interface GroupingInput {
  mine: readonly PullRequest[]
  review: readonly PullRequest[]
}

export interface GroupingOptions {
  staleDays: number
  ignoreBots: boolean
  now: Date
}

export interface Counts {
  mine: number
  failing: number
  review: number
}

const DAY_MS = 86_400_000

function uniqueByUrl(prs: readonly PullRequest[]): PullRequest[] {
  return [...new Map(prs.map((pr) => [pr.url, pr])).values()]
}

function compareUpdatedDesc(left: PullRequest, right: PullRequest): number {
  const delta = Date.parse(right.updatedAt) - Date.parse(left.updatedAt)
  return delta !== 0 && !Number.isNaN(delta) ? delta : right.number - left.number
}

function groupByRepo(prs: readonly PullRequest[]): RepoGroup[] {
  const byRepo = new Map<string, PullRequest[]>()
  for (const pr of [...prs].sort(compareUpdatedDesc)) byRepo.set(pr.repo, [...(byRepo.get(pr.repo) ?? []), pr])

  const labels = repoLabels(byRepo.keys())
  const groups = [...byRepo].map(([repo, repoPrs]) => ({ repo, label: labels.get(repo) ?? repo, prs: repoPrs }))
  return groups.sort((a, b) => a.label.localeCompare(b.label, undefined, { sensitivity: 'base' }))
}

function toSection(id: SectionId, prs: readonly PullRequest[]): Section {
  const sorted = [...prs].sort(compareUpdatedDesc)
  return { id, prs: sorted, repos: groupByRepo(sorted) }
}

export function groupPullRequests(input: GroupingInput, options: GroupingOptions): SectionMap {
  const mine = uniqueByUrl(input.mine)
  const mineUrls = new Set(mine.map((pr) => pr.url))
  const cutoff = options.now.getTime() - options.staleDays * DAY_MS
  const isFresh = (pr: PullRequest): boolean => Date.parse(pr.updatedAt) >= cutoff

  const open = mine.filter((pr) => !pr.isDraft)
  const active = open.filter(isFresh)
  const waiting = active.filter((pr) => pr.hasPendingReviewRequests || pr.review === 'required')
  const review = uniqueByUrl(input.review).filter(
    (pr) => !pr.isDraft && !mineUrls.has(pr.url) && !(options.ignoreBots && pr.authorIsBot),
  )

  const byId: Record<SectionId, PullRequest[]> = {
    mine: active,
    review,
    waiting,
    drafts: mine.filter((pr) => pr.isDraft),
    old: open.filter((pr) => !isFresh(pr)),
  }
  return Object.fromEntries(SECTION_IDS.map((id) => [id, toSection(id, byId[id])])) as SectionMap
}

// Keeps the pull requests that pass `keep`, in every section. Sections stay, possibly empty.
export function filterSections(sections: SectionMap, keep: (pr: PullRequest) => boolean): SectionMap {
  return Object.fromEntries(SECTION_IDS.map((id) => [id, toSection(id, sections[id].prs.filter(keep))])) as SectionMap
}

export function summarizeCounts(sections: SectionMap): Counts {
  return {
    mine: sections.mine.prs.length,
    failing: sections.mine.prs.filter((pr) => pr.checks === 'failure').length,
    review: sections.review.prs.length,
  }
}
