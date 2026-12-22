export type NotesBlock = { kind: 'title' | 'heading'; text: string } | { kind: 'item'; text: string; body: string[] }

// Reads the Markdown that buildReleaseNotes writes: a title, headings and bullet lines with optional indented body lines.
export function parseNotes(markdown: string): NotesBlock[] {
  const blocks: NotesBlock[] = []
  for (const line of markdown.split('\n')) {
    const last = blocks[blocks.length - 1]
    if (line.startsWith('### ')) blocks.push({ kind: 'heading', text: line.slice(4) })
    else if (line.startsWith('## ')) blocks.push({ kind: 'title', text: line.slice(3) })
    else if (line.startsWith('- ')) blocks.push({ kind: 'item', text: line.slice(2), body: [] })
    else if (line.startsWith('  ') && last?.kind === 'item') last.body.push(line.trim())
  }
  return blocks
}

// Splits a line into plain text and `code` spans.
export function codeSpans(text: string): { text: string; code: boolean }[] {
  return text.split(/(`[^`]*`)/).filter((part) => part !== '').map((part) => (part.startsWith('`') && part.endsWith('`') && part.length > 1 ? { text: part.slice(1, -1), code: true } : { text: part, code: false }))
}
