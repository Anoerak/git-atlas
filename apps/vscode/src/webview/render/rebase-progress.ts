import type { StatusData } from '../../core/model/status.ts'
import { helpText, segments, stepText } from '../../core/rebase/progress-text.ts'
import { cloneTemplate, slot } from '../dom/template.ts'

// The banner at the top of the Changes tab while a rebase waits for the user.
export function rebaseBanner(status: StatusData): HTMLElement | null {
  const progress = status.rebase
  if (!progress) return null
  const banner = cloneTemplate('t-rebase-progress')
  slot(banner, 'branch').textContent = progress.onto ? `${progress.branch ?? 'HEAD'} onto ${progress.onto}` : (progress.branch ?? '')
  slot(banner, 'bar').replaceChildren(
    ...segments(progress).map((kind) => {
      const part = document.createElement('i')
      part.className = kind === 'todo' ? '' : `is-${kind}`
      part.classList.toggle('is-edit', kind === 'current' && progress.reason === 'edit')
      return part
    }),
  )
  slot(banner, 'step').textContent = stepText(progress)
  slot(banner, 'help').textContent = helpText(progress, status.conflicted.length)
  // Git refuses to continue while files are unresolved, so the button waits for them.
  const next = slot<HTMLButtonElement>(banner, 'continue')
  next.disabled = progress.reason === 'conflict' && status.conflicted.length > 0
  next.title = next.disabled ? 'Resolve and stage the conflicting files first' : 'Carry on with the next commit'
  return banner
}
