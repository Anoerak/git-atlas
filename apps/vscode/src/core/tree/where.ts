import { shortName } from '../format/name.ts'
import { relativeTime } from '../format/time.ts'
import { shortHash } from '../model/commit.ts'

export interface CommitInfo {
  hash: string
  subject: string
  author: string
  time: number
}

// What git said about where a commit went; the host collects it and buildWhere turns it into the story.
export interface WhereFacts {
  commit: CommitInfo
  // The main branch as the graph names it, such as main; null when the repository has none.
  base: string | null
  inBase: boolean
  // The commit is on the first-parent line of the base itself.
  direct: boolean
  writtenOn: string | null
  // The merge that brought the commit into the base.
  merge: CommitInfo | null
  reached: { branch: string; via: CommitInfo }[]
  have: string[]
  missing: string[]
  // Tags that contain the commit, oldest first.
  tags: { name: string; time: number }[]
  latestTag: { name: string; time: number } | null
}

export interface WhereStep {
  strong: string
  rest: string
  // A branch drawn as a chip after the text.
  chip: string | null
  detail: string
  // A step that did not happen yet is drawn dashed.
  pending: boolean
}

export interface WhereData {
  hash: string
  subject: string
  author: string
  time: number
  stats: { branches: number; tags: number; pullRequest: number | null }
  steps: WhereStep[]
  have: string[]
  missing: string[]
  // The same story as plain text, for the Copy button.
  text: string
}

const PULL_REQUEST = /(?:^Merge pull request #|\(#)(\d+)/
const MERGED_BRANCH = /^Merge (?:remote-tracking )?branch '([^']+)'/

const info = (item: CommitInfo, now: number): string => `${shortHash(item.hash)} · ${shortName(item.author)} · ${relativeTime(item.time, now)}`
const withSubject = (item: CommitInfo, now: number): string => `${shortHash(item.hash)} ${item.subject} · ${shortName(item.author)} · ${relativeTime(item.time, now)}`

function releaseStep(facts: WhereFacts, now: number): WhereStep {
  const first = facts.tags[0]
  if (first) return { strong: `First released in ${first.name}`, rest: '', chip: null, detail: `Tagged ${relativeTime(first.time, now)}`, pending: false }
  const { base, latestTag, inBase } = facts
  if (!latestTag) return { strong: 'Not in a release yet', rest: '', chip: null, detail: 'This repository has no tags.', pending: true }
  const cut = `The latest tag, ${latestTag.name}, was cut ${relativeTime(latestTag.time, now)}`
  const detail = inBase && base ? `${cut}, before this was merged. The next release from ${base} will include it.` : `${cut}. This commit is not in ${base ?? 'the main branch'} yet, so no release from there has it.`
  return { strong: 'Not in a release yet', rest: '', chip: null, detail, pending: true }
}

function steps(facts: WhereFacts, now: number): WhereStep[] {
  const { commit, base, direct, writtenOn, merge } = facts
  const list: WhereStep[] = []
  if (direct && base) list.push({ strong: 'Committed', rest: ' on', chip: base, detail: info(commit, now), pending: false })
  else list.push({ strong: 'Written', rest: writtenOn ? ' on' : '', chip: writtenOn, detail: info(commit, now), pending: false })
  if (merge && base) {
    const number = PULL_REQUEST.exec(merge.subject)?.[1]
    list.push({ strong: `Merged into ${base}`, rest: number ? ` by pull request #${number}` : '', chip: null, detail: withSubject(merge, now), pending: false })
  }
  for (const { branch, via } of facts.reached) {
    const merged = MERGED_BRANCH.exec(via.subject)?.[1]
    list.push({ strong: `Reached ${branch}`, rest: merged ? ` when ${merged} was merged in` : '', chip: null, detail: withSubject(via, now), pending: false })
  }
  list.push(releaseStep(facts, now))
  return list
}

const plain = (step: WhereStep): string => `${step.strong}${step.rest}${step.chip ? ` ${step.chip}` : ''}: ${step.detail}`

export function buildWhere(facts: WhereFacts, now: number): WhereData {
  const { commit } = facts
  const list = steps(facts, now)
  const number = PULL_REQUEST.exec(facts.merge?.subject ?? '')?.[1] ?? PULL_REQUEST.exec(commit.subject)?.[1]
  const text = [
    `Where did ${shortHash(commit.hash)} go?`,
    `${commit.subject} (${shortName(commit.author)}, ${relativeTime(commit.time, now)})`,
    '',
    ...list.map(plain),
    '',
    `Branches that have it: ${facts.have.join(', ') || 'none'}`,
    `Branches that do not: ${facts.missing.join(', ') || 'none'}`,
  ].join('\n')
  return {
    hash: commit.hash,
    subject: commit.subject,
    author: commit.author,
    time: commit.time,
    stats: { branches: facts.have.length, tags: facts.tags.length, pullRequest: number ? Number(number) : null },
    steps: list,
    have: facts.have,
    missing: facts.missing,
    text,
  }
}
