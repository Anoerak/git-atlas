import { DROPPED_TAGS, KEPT_TAGS, keepAttributes } from '../../core/pr/view/html-policy.ts'
import type { AttrMap } from '../../core/pr/view/html-policy.ts'

// Nested boxes deeper than this are written out as plain text, so a hostile body cannot overflow the stack.
const MAX_DEPTH = 40

function attributesOf(element: Element): AttrMap {
  return Object.fromEntries(Array.from(element.attributes, (attribute) => [attribute.name, attribute.value]))
}

function copyInto(from: Node, into: Node, depth: number): void {
  for (const child of Array.from(from.childNodes)) {
    if (child.nodeType === Node.TEXT_NODE) {
      into.appendChild(document.createTextNode(child.textContent ?? ''))
      continue
    }
    if (child.nodeType !== Node.ELEMENT_NODE) continue
    const element = child as Element
    const tag = element.localName
    if (DROPPED_TAGS.has(tag)) continue
    if (!KEPT_TAGS.has(tag) || depth >= MAX_DEPTH) {
      // An element that is not on the list loses its tags and keeps its text.
      copyInto(element, into, depth)
      continue
    }
    const copy = document.createElement(tag)
    for (const [name, value] of Object.entries(keepAttributes(tag, attributesOf(element)))) copy.setAttribute(name, value)
    copyInto(element, copy, depth + 1)
    into.appendChild(copy)
  }
}

// The HTML GitHub rendered, read in a document that runs and loads nothing, and rebuilt here from what the policy lets through.
export function htmlBody(html: string): DocumentFragment {
  const inert = new DOMParser().parseFromString(html, 'text/html')
  const fragment = document.createDocumentFragment()
  copyInto(inert.body, fragment, 0)
  return fragment
}
