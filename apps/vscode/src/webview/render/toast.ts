import { byId, cloneTemplate, slot } from '../dom/template.ts'

export interface ToastAction {
  label: string
  run: () => void
}

let timer: ReturnType<typeof setTimeout> | undefined

export function dismissToast(): void {
  clearTimeout(timer)
  byId('card-host').querySelector('.ui-toast')?.remove()
}

// A short message at the foot of the page with the one thing the user may want to do about it, such as undo.
export function showToast(text: string, actions: ToastAction[], ms = 6000): void {
  dismissToast()
  const element = cloneTemplate('t-toast')
  slot(element, 'text').textContent = text
  slot(element, 'actions').append(
    ...actions.map((action) => {
      const button = document.createElement('button')
      button.type = 'button'
      button.className = 'ui-link'
      button.textContent = action.label
      button.addEventListener('click', () => {
        dismissToast()
        action.run()
      })
      return button
    }),
  )
  byId('card-host').append(element)
  timer = setTimeout(dismissToast, ms)
}
