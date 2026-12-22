import { formatClock } from '../../core/pr/format/age.ts'
import { byId, cloneTemplate } from '../dom/template.ts'
import { prAction } from '../app/pr-flow.ts'
import { state } from '../state/store.ts'

interface Part {
  text: string
  scope?: string
  tab?: string
}

function parts(): Part[] {
  if (state.page === 'inbox') {
    const { unread, participating } = state.pr.inbox
    return [unread > 0 ? { text: `${unread} unread`, tab: 'unread' } : { text: 'All read' }, ...(participating > 0 ? [{ text: `${participating} you take part in`, tab: 'participating' }] : [])]
  }
  const { counts, status } = state.pr.pr
  if (status !== 'ready') return []
  return [
    ...(counts.review > 0 ? [{ text: `${counts.review} to review`, scope: 'need' }] : []),
    ...(counts.failing > 0 ? [{ text: `${counts.failing} failing`, scope: 'need' }] : []),
    { text: `${counts.mine} yours`, scope: 'mine' },
  ]
}

const fetched = (): string | null => (state.page === 'inbox' ? state.pr.inbox.fetchedAt : state.pr.pr.fetchedAt)

// The line above the list: the counts that matter, each a link to the group it counts, and when it was read.
export function renderStatus(): void {
  const host = byId('prs-status')
  const data = state.page === 'inbox' ? state.pr.inbox : state.pr.pr
  if (data.status !== 'ready') return host.replaceChildren()
  const line = cloneTemplate('t-prs-status')
  const partsHost = line.querySelector<HTMLElement>('[data-slot="parts"]')!
  for (const part of parts()) {
    if (!part.scope && !part.tab) {
      const text = document.createElement('span')
      text.textContent = part.text
      partsHost.append(text)
      continue
    }
    const button = cloneTemplate('t-prs-part')
    button.textContent = part.text
    button.dataset.scope = part.scope ?? ''
    button.dataset.tab = part.tab ?? ''
    partsHost.append(button)
  }
  const when = fetched()
  const summary = data.filterSummary
  line.querySelector<HTMLElement>('[data-slot="tail"]')!.textContent = [summary, when && state.mode === 'sidebar' ? `read ${formatClock(new Date(when))}` : ''].filter(Boolean).join(' · ')
  host.replaceChildren(line)
  const notice = data.notice
  if (notice) {
    const strip = document.createElement('div')
    strip.className = `ui-prstatus__notice ui-prstatus__notice--${notice.level}`
    strip.textContent = notice.text
    if (notice.code === 'saml') {
      const again = document.createElement('button')
      again.type = 'button'
      again.className = 'ui-link'
      again.textContent = 'Sign in again'
      again.addEventListener('click', () => void prAction({ kind: 'signInAgain' }))
      strip.append(' ', again)
    }
    host.append(strip)
  }
}
