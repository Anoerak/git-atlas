type ActionHandler = (element: HTMLElement, event: MouseEvent) => void | Promise<void>

const handlers = new Map<string, ActionHandler>()

export function onAction(name: string, handler: ActionHandler): void {
  handlers.set(name, handler)
}

// One delegate for every [data-action] in the page and in the cloned templates.
export function installActionDelegate(): void {
  document.addEventListener('click', (event) => {
    const element = (event.target as Element).closest<HTMLElement>('[data-action]')
    if (!element || (element as HTMLButtonElement).disabled) return
    const handler = handlers.get(element.dataset.action ?? '')
    if (handler) void handler(element, event)
  })
}
