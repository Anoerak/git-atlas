import type { OperationKind } from '../../core/model/status.ts'
import { byId, cloneTemplate, setIcon, setText, slot } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'
import { stepText } from '../../core/rebase/progress-text.ts'
import type { Notice } from '../state/app-state.ts'

const OPERATION_LABEL: Record<OperationKind, string> = { merge: 'Merge', rebase: 'Rebase', 'cherry-pick': 'Cherry-pick', revert: 'Revert' }

function operationBanner(operation: OperationKind): HTMLElement {
  const banner = cloneTemplate('t-notice')
  setText(banner, 'text', `${OPERATION_LABEL[operation]} in progress. Resolve any conflicts and stage the files, then continue.`)
  slot(banner, 'continue').hidden = false
  slot(banner, 'abort').hidden = false
  slot(banner, 'dismiss').hidden = true
  return banner
}

// A rebase is continued in the Changes tab, which has the whole story; elsewhere this points there.
function rebaseNotice(): HTMLElement | null {
  const progress = state.status?.rebase
  if (!progress || state.view === 'changes') return null
  const banner = cloneTemplate('t-notice')
  setText(banner, 'text', `Rebase in progress. ${stepText(progress)}`)
  slot(banner, 'changes').hidden = false
  slot(banner, 'dismiss').hidden = true
  return banner
}

function messageBanner(notice: Notice): HTMLElement {
  const banner = cloneTemplate('t-notice')
  banner.classList.toggle('ui-notice--error', notice.kind === 'error')
  setIcon(banner.querySelector('.ui-notice__icon')!, notice.kind === 'error' ? 'x' : 'check')
  setText(banner, 'text', notice.text)
  slot(banner, 'output').hidden = !notice.output
  return banner
}

export function initNotice(): void {
  const host = byId('notice-host')
  const render = () => {
    const operation = state.status?.operation
    if (operation === 'rebase' && state.status?.rebase) host.replaceChildren(...[rebaseNotice()].filter((banner) => banner !== null))
    else if (operation) host.replaceChildren(operationBanner(operation))
    else if (state.notice) host.replaceChildren(messageBanner(state.notice))
    else host.replaceChildren()
  }
  watch(['notice', 'status', 'view'], render)
  render()
}
