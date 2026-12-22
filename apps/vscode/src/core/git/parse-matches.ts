import type { SearchMatch, SearchQuery } from '../model/search.ts'

export type LineTest = (line: string) => boolean

const MAX_FILES = 3
const MAX_LINE = 160
const MARKER = '\x01'

const clip = (line: string): string => (line.length > MAX_LINE ? `${line.slice(0, MAX_LINE)}…` : line.trimEnd())
const cleanPath = (path: string): string => path.replace(/\t.*$/, '').replace(/^[ab]\//, '')

// The same test git ran, applied to a line of the patch to find the first line that matched.
export function lineTest(query: SearchQuery): LineTest {
  const { text, regex, matchCase } = query
  if (regex) {
    try {
      const pattern = new RegExp(text, matchCase ? '' : 'i')
      return (line) => pattern.test(line)
    } catch {
      return () => false
    }
  }
  const needle = matchCase ? text : text.toLowerCase()
  return (line) => (matchCase ? line : line.toLowerCase()).includes(needle)
}

// Reads `git log -p -U0 --format=%x01%H`: per commit, the first matching changed line of up to three files.
export function parsePatchMatches(output: string, test: LineTest): Map<string, SearchMatch[]> {
  const found = new Map<string, SearchMatch[]>()
  let hash = ''
  let oldPath = ''
  let file: string | null = null
  let inHeader = false
  for (const line of output.split('\n')) {
    if (line.startsWith(MARKER)) {
      hash = line.slice(1).trim()
      file = null
      inHeader = false
    } else if (line.startsWith('diff --git ')) inHeader = true
    else if (line.startsWith('@@')) inHeader = false
    else if (inHeader && line.startsWith('--- ')) oldPath = cleanPath(line.slice(4))
    else if (inHeader && line.startsWith('+++ ')) file = line.slice(4).startsWith('/dev/null') ? oldPath : cleanPath(line.slice(4))
    else if (!inHeader && hash && file !== null && (line[0] === '+' || line[0] === '-') && test(line.slice(1))) {
      const list = found.get(hash) ?? []
      if (list.length < MAX_FILES && !list.some((match) => match.path === file)) found.set(hash, [...list, { path: file, line: clip(line) }])
    }
  }
  return found
}

// Reads `git log --name-only --format=%x01%H`.
export function parseNameMatches(output: string): Map<string, SearchMatch[]> {
  const found = new Map<string, SearchMatch[]>()
  let hash = ''
  for (const line of output.split('\n')) {
    if (line.startsWith(MARKER)) hash = line.slice(1).trim()
    else if (hash && line.trim() !== '') {
      const list = found.get(hash) ?? []
      if (list.length < MAX_FILES) found.set(hash, [...list, { path: line, line: null }])
    }
  }
  return found
}
