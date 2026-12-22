export const isMac = navigator.platform.toLowerCase().startsWith('mac')

// Shortcut prefix as it is written on this platform.
export const modifierLabel = isMac ? '⌘' : 'Ctrl+'

export const hasModifier = (event: KeyboardEvent | MouseEvent): boolean => (isMac ? event.metaKey : event.ctrlKey)
