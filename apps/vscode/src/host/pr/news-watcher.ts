import * as vscode from 'vscode'
import { collectNews, diffNews, normalizeSeen, sameSeen, sourceStates } from '../../core/pr/model/news.ts'
import type { NewsItem } from '../../core/pr/model/news.ts'
import { groupFor } from '../../core/pr/view/pr-page.ts'
import { debounce } from './debounce.ts'
import type { PullRequests } from './pull-requests.ts'
import { readPrSettings } from './settings-source.ts'

const SEEN_KEY = 'gitAtlas.alerts.seen.v1'
// Both stores refresh on the same trigger and land a moment apart. Waiting lets one look cover both,
// so one event is announced once.
const SETTLE_MS = 2000

// Remembers what was there the last time and tells `announce` about what is new. It keeps remembering
// when the toasts are off, so turning them on later does not announce what was already there.
export function watchNews(pull: PullRequests, memento: vscode.Memento, announce: (items: NewsItem[]) => void): vscode.Disposable {
  const { store, notifications } = pull
  let seen = normalizeSeen(memento.get(SEEN_KEY))
  let disposed = false

  const look = (): void => {
    if (disposed) return
    const settings = readPrSettings()
    const states = sourceStates(
      { status: store.status, hasNotice: store.notice !== undefined },
      { status: notifications.status, hasNotice: notifications.notice !== undefined },
    )
    const sections = groupFor(store.snapshot, settings, new Date())
    const { fresh, next } = diffNews(collectNews(sections, notifications.all), seen, states)
    if (!sameSeen(seen, next)) {
      seen = next
      void memento.update(SEEN_KEY, seen)
    }
    if (!settings.notifyEnabled) return
    const wanted = fresh.filter((item) => settings.notifyEvents.includes(item.kind))
    if (wanted.length > 0) announce(wanted)
  }

  const schedule = debounce(look, SETTLE_MS)
  return vscode.Disposable.from(pull.onDidChange(schedule), { dispose: () => { disposed = true } })
}
