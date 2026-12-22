// What may stay of the HTML GitHub renders for a description or a comment. It is text other people wrote: only what is listed here is
// kept, everything else is cut. VS Code's own policy for the page (no inline script, no frames) is a second wall behind this one.
export type AttrMap = Record<string, string>

// Kept as they are, with their children.
export const KEPT_TAGS: ReadonlySet<string> = new Set([
  'p', 'br', 'hr', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'ul', 'ol', 'li', 'blockquote', 'pre', 'code', 'em', 'strong', 'b', 'i', 'del', 's', 'ins', 'sub', 'sup', 'kbd', 'mark',
  'a', 'img', 'table', 'thead', 'tbody', 'tfoot', 'tr', 'th', 'td', 'details', 'summary', 'div', 'span', 'input', 'dl', 'dt', 'dd',
])

// Removed with everything inside: their content is code or markup, not text.
export const DROPPED_TAGS: ReadonlySet<string> = new Set([
  'script', 'style', 'iframe', 'frame', 'frameset', 'object', 'embed', 'applet', 'form', 'svg', 'math', 'link', 'meta', 'base', 'template', 'noscript',
  'textarea', 'select', 'option', 'button', 'audio', 'video', 'source', 'canvas', 'title', 'head',
])

const DIGITS = /^\d{1,5}$/

function parsed(value: string): URL | undefined {
  try {
    return new URL(value.trim())
  } catch {
    // A relative address means nothing here.
    return undefined
  }
}

export function safeLink(value: string): string | undefined {
  const url = parsed(value)
  return url && (url.protocol === 'https:' || url.protocol === 'http:') ? url.href : undefined
}

// Pictures are https only.
export function safePicture(value: string): string | undefined {
  const url = parsed(value)
  return url?.protocol === 'https:' ? url.href : undefined
}

function pick(attrs: AttrMap, names: readonly string[]): AttrMap {
  return Object.fromEntries(names.filter((name) => name in attrs).map((name) => [name, attrs[name]!]))
}

// The attributes an element of a kept tag may keep; none of them can run code.
export function keepAttributes(tag: string, attrs: AttrMap): AttrMap {
  switch (tag) {
    case 'a': {
      const href = attrs.href === undefined ? undefined : safeLink(attrs.href)
      return { ...(href ? { href, rel: 'noopener noreferrer' } : {}), ...pick(attrs, ['title']) }
    }
    case 'img': {
      const src = attrs.src === undefined ? undefined : safePicture(attrs.src)
      const size = Object.fromEntries((['width', 'height'] as const).filter((name) => DIGITS.test(attrs[name] ?? '')).map((name) => [name, attrs[name]!]))
      return src ? { src, referrerpolicy: 'no-referrer', ...pick(attrs, ['alt', 'title']), ...size } : {}
    }
    case 'input':
      // A task list checkbox, which only shows its state.
      return attrs.type === 'checkbox' ? { type: 'checkbox', disabled: '', ...pick(attrs, ['checked']) } : {}
    case 'td':
    case 'th':
      return pick(attrs, ['align', 'colspan', 'rowspan'].filter((name) => name === 'align' || DIGITS.test(attrs[name] ?? '')))
    case 'ol':
      return DIGITS.test(attrs.start ?? '') ? { start: attrs.start! } : {}
    case 'details':
      return pick(attrs, ['open'])
    default:
      return {}
  }
}
