import type { MenuItem } from '../../menu/types.ts'
import type { InboxItem } from './inbox-page.ts'

// The right-click menu of one notification.
export function inboxRowMenu(item: InboxItem): MenuItem[] {
  return [
    { label: 'Open', hint: '↵', command: { type: 'pr-run', action: { kind: 'openThread', id: item.id } } },
    { label: 'Open on GitHub', hint: '⌘↵', command: { type: 'pr-run', action: { kind: 'browser', url: item.webUrl } } },
    { label: 'Mark as read', separator: true, disabled: !item.unread, command: { type: 'pr-run', action: { kind: 'markRead', id: item.id } } },
    { label: 'Mark as done', command: { type: 'pr-run', action: { kind: 'markDone', id: item.id } } },
    { label: 'Mute thread', command: { type: 'pr-run', action: { kind: 'mute', id: item.id } } },
    { label: 'Copy link', separator: true, command: { type: 'copy', text: item.webUrl } },
  ]
}
