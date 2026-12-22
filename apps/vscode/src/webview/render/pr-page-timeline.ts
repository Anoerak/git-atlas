import { parsePatch } from '../../core/diff/parse-patch.ts'
import type { PullComment, PullConversation, PullReview, ReviewThread } from '../../core/pr/model/pull-conversation.ts'
import { buildTimeline, roleOf } from '../../core/pr/view/pull-timeline.ts'
import { prAction } from '../app/pr-flow.ts'
import { fillAvatarUrl } from '../dom/avatar.ts'
import { htmlBody } from '../dom/html-body.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { ago } from './pr-page-facts.ts'

// A diff in a thread shows only the last lines of its hunk: the ones the comment is about.
const HUNK_LINES = 4

const VERDICT_TEXT: Record<PullReview['verdict'], string> = { approved: 'approved', changesRequested: 'requested changes', dismissed: 'review was dismissed', pending: 'started a review', commented: 'reviewed' }

function body(html: string): DocumentFragment {
  return htmlBody(html)
}

function commentCard(comment: PullComment, pullAuthor: string): HTMLElement {
  const card = cloneTemplate('t-prp-comment')
  fillAvatarUrl(slot(card, 'avatar'), comment.author, comment.avatarUrl)
  slot(card, 'author').textContent = comment.author
  slot(card, 'when').textContent = `commented ${ago(comment.createdAt)}`
  const role = slot(card, 'role')
  role.textContent = roleOf(comment.author, comment.association, pullAuthor)
  role.hidden = role.textContent === ''
  const text = slot(card, 'body')
  text.append(body(comment.html))
  if (text.childNodes.length === 0) text.classList.add('is-empty')
  if (text.childNodes.length === 0) text.textContent = 'No description provided.'
  return card
}

function reviewEvent(review: PullReview, threads: readonly ReviewThread[], pullAuthor: string): HTMLElement[] {
  const event = cloneTemplate('t-prp-event')
  event.classList.add(`ui-prev--${review.verdict}`)
  setIcon(event.querySelector('.ui-prev__icon')!, review.verdict === 'approved' ? 'ok' : 'comment')
  fillAvatarUrl(slot(event, 'avatar'), review.author, review.avatarUrl)
  const text = slot(event, 'text')
  const who = Object.assign(document.createElement('b'), { textContent: review.author })
  // A thread is one comment on a line, whatever was answered under it.
  const left = threads.length > 0 ? ` and left ${threads.length} ${threads.length === 1 ? 'comment' : 'comments'}` : ''
  text.append(who, ` ${VERDICT_TEXT[review.verdict]}${left} · ${ago(review.submittedAt)}`)
  const extra = review.html === '' ? [] : [commentCard({ id: review.id, author: review.author, avatarUrl: review.avatarUrl, association: '', createdAt: review.submittedAt, html: review.html, url: review.url, diffHunk: '', reviewId: review.id }, pullAuthor)]
  return [event, ...extra, ...threads.map((thread) => threadBox(thread))]
}

function hunkLines(hunk: string): HTMLElement[] {
  const lines = parsePatch(hunk).hunks.flatMap((part) => part.lines).slice(-HUNK_LINES)
  return lines.map((line) => {
    const row = cloneTemplate('t-prp-diffline')
    row.dataset.kind = line.kind
    row.querySelector('.ui-prd__no--old')!.textContent = line.oldNo === undefined ? '' : String(line.oldNo)
    row.querySelector('.ui-prd__no--new')!.textContent = line.newNo === undefined ? '' : String(line.newNo)
    row.querySelector('.ui-prd__mark')!.textContent = line.kind === 'add' ? '+' : line.kind === 'del' ? '−' : ''
    row.querySelector('.ui-prd__code')!.textContent = line.text
    return row
  })
}

export function threadComment(comment: PullComment): HTMLElement {
  const element = cloneTemplate('t-prp-threadcomment')
  fillAvatarUrl(slot(element, 'avatar'), comment.author, comment.avatarUrl)
  slot(element, 'author').textContent = comment.author
  slot(element, 'when').textContent = ago(comment.createdAt)
  slot(element, 'body').append(body(comment.html))
  return element
}

export function threadBox(thread: ReviewThread, withFile = true): HTMLElement {
  const box = cloneTemplate('t-prp-thread')
  const file = box.querySelector<HTMLElement>('.ui-prth__file')!
  file.hidden = !withFile
  slot(box, 'path').textContent = thread.path
  slot(box, 'line').textContent = thread.line === undefined ? '' : `line ${thread.line}`
  const tag = slot(box, 'tag')
  tag.hidden = !thread.isOutdated
  tag.textContent = 'Outdated'
  const first = thread.comments[0]
  slot(box, 'hunk').replaceChildren(...(first ? hunkLines(first.diffHunk) : []))
  slot(box, 'comments').replaceChildren(...thread.comments.map(threadComment))
  const state = slot(box, 'state')
  state.textContent = thread.isResolved ? 'Resolved' : 'Unresolved'
  state.dataset.resolved = String(thread.isResolved)
  const url = first?.url ?? ''
  const reply = box.querySelector<HTMLButtonElement>('[data-action="prp-reply"]')!
  reply.hidden = url === ''
  reply.addEventListener('click', () => void prAction({ kind: 'browser', url }))
  return box
}

function more(count: number, url: string): HTMLElement {
  const element = cloneTemplate('t-prp-more')
  slot(element, 'text').textContent = `${count} more ${count === 1 ? 'item is' : 'items are'} on GitHub. `
  element.querySelector('button')!.addEventListener('click', () => void prAction({ kind: 'browser', url }))
  return element
}

// The description, the commits event and then what people said, in the order it happened.
export function timelineNodes(conversation: PullConversation): HTMLElement[] {
  const nodes: HTMLElement[] = [commentCard({ id: 'description', author: conversation.author, avatarUrl: conversation.avatarUrl, association: '', createdAt: conversation.createdAt, html: conversation.descriptionHtml, url: conversation.url, diffHunk: '', reviewId: '' }, conversation.author)]
  if (conversation.commitCount > 0) nodes.push(commitsEvent(conversation))
  const { entries, hidden } = buildTimeline(conversation)
  for (const entry of entries) {
    if (entry.kind === 'comment') nodes.push(commentCard(entry.comment, conversation.author))
    else if (entry.kind === 'review') nodes.push(...reviewEvent(entry.review, entry.threads, conversation.author))
    else nodes.push(threadBox(entry.thread))
  }
  if (hidden > 0) nodes.push(more(hidden, conversation.url))
  return nodes
}

function commitsEvent(conversation: PullConversation): HTMLElement {
  const event = cloneTemplate('t-prp-event')
  fillAvatarUrl(slot(event, 'avatar'), conversation.author, conversation.avatarUrl)
  const text = slot(event, 'text')
  const rest = conversation.commitCount - conversation.commitHashes.length
  text.append(Object.assign(document.createElement('b'), { textContent: conversation.author }), ` pushed ${conversation.commitCount} ${conversation.commitCount === 1 ? 'commit' : 'commits'} `)
  for (const hash of conversation.commitHashes) text.append(Object.assign(document.createElement('code'), { textContent: hash, className: 'ui-prev__hash' }), ' ')
  if (rest > 0) text.append(`and ${rest} more`)
  return event
}
