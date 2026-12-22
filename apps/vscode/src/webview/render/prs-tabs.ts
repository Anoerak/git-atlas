import { changeInboxView } from '../app/pr-flow.ts'
import { state } from '../state/store.ts'

export type InboxTabId = 'unread' | 'participating' | 'all'

export interface InboxTab {
  id: InboxTabId
  label: string
  count: number
  active: boolean
}

// Unread, the ones you take part in, or everything: two switches of the saved inbox view seen as one choice.
export function inboxTabs(): InboxTab[] {
  const { view, unread, participating, total } = state.pr.inbox
  const current: InboxTabId = view.unreadOnly ? 'unread' : view.participating ? 'participating' : 'all'
  return [
    { id: 'unread', label: 'Unread', count: unread, active: current === 'unread' },
    { id: 'participating', label: 'Participating', count: participating, active: current === 'participating' },
    { id: 'all', label: 'All', count: total, active: current === 'all' },
  ]
}

export function chooseInboxTab(id: InboxTabId): void {
  void changeInboxView({ unreadOnly: id === 'unread', participating: id === 'participating' })
}
