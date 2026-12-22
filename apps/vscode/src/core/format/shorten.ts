const ELLIPSIS = '…'
const HEAD_SHARE = 0.4

// Keeps `keep` characters of the text and puts an ellipsis in place of the rest, in the middle. The tail gets the larger share,
// since the end of a branch name is what tells branches apart.
export function middleShorten(text: string, keep: number): string {
  if (keep >= text.length) return text
  const kept = Math.max(1, Math.floor(keep))
  const head = Math.floor(kept * HEAD_SHARE)
  return `${text.slice(0, head)}${ELLIPSIS}${text.slice(text.length - (kept - head))}`
}
