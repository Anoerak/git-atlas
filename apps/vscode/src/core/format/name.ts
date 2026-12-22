// "Mira Kovac" becomes "Mira K."; a single word stays as it is.
export function shortName(name: string): string {
  const parts = name.trim().split(/\s+/)
  const last = parts.length > 1 ? parts[parts.length - 1]! : ''
  return last === '' ? (parts[0] ?? '') : `${parts[0]} ${[...last][0]!.toUpperCase()}.`
}
