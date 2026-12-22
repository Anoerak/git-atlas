import type { Range } from '../../core/format/highlight.ts'

// Sets the text of an element with <mark> around each range; text is never read as markup.
export function setHighlighted(element: HTMLElement, text: string, ranges: Range[]): void {
  const nodes: (Node | string)[] = []
  let at = 0
  for (const [start, end] of ranges) {
    if (start > at) nodes.push(text.slice(at, start))
    const mark = document.createElement('mark')
    mark.textContent = text.slice(start, end)
    nodes.push(mark)
    at = end
  }
  if (at < text.length) nodes.push(text.slice(at))
  element.replaceChildren(...nodes)
}
