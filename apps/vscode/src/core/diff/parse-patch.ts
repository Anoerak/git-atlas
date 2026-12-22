export type PatchLineKind = 'context' | 'add' | 'del'

export interface PatchLine {
  kind: PatchLineKind
  oldNo: number | undefined
  newNo: number | undefined
  text: string
}

export interface PatchHunk {
  header: string
  lines: PatchLine[]
}

export interface ParsedPatch {
  hunks: PatchHunk[]
  // True when the patch was longer than the limit and the rest was left out.
  truncated: boolean
}

const HUNK = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/
// A page that draws every line of a huge generated file would stall the view.
export const MAX_PATCH_LINES = 4000

// GitHub's `patch` is a unified diff without the file headers: hunks only.
export function parsePatch(patch: string, limit = MAX_PATCH_LINES): ParsedPatch {
  const hunks: PatchHunk[] = []
  let current: PatchHunk | undefined
  let oldNo = 0
  let newNo = 0
  let count = 0
  for (const raw of patch.split('\n')) {
    const start = HUNK.exec(raw)
    if (start) {
      current = { header: raw, lines: [] }
      hunks.push(current)
      oldNo = Number(start[1])
      newNo = Number(start[2])
      continue
    }
    // Text before the first hunk, and the "\ No newline at end of file" marker, are not lines of the file.
    if (!current || raw.startsWith('\\')) continue
    if (count >= limit) return { hunks, truncated: true }
    const sign = raw[0]
    const text = raw.slice(1)
    if (sign === '+') current.lines.push({ kind: 'add', oldNo: undefined, newNo: newNo++, text })
    else if (sign === '-') current.lines.push({ kind: 'del', oldNo: oldNo++, newNo: undefined, text })
    else if (sign === ' ' || raw === '') current.lines.push({ kind: 'context', oldNo: oldNo++, newNo: newNo++, text })
    else continue
    count += 1
  }
  // The last "line" of a patch that ends with a newline is empty and is not a context line.
  const last = hunks.at(-1)?.lines.at(-1)
  if (last && last.kind === 'context' && last.text === '' && patch.endsWith('\n')) {
    hunks.at(-1)!.lines.pop()
  }
  return { hunks, truncated: false }
}

export interface SplitRow {
  left: PatchLine | undefined
  right: PatchLine | undefined
}

// Side by side: a run of removed lines sits next to the run of added lines that follows it, line by line.
export function splitRows(lines: readonly PatchLine[]): SplitRow[] {
  const rows: SplitRow[] = []
  let removed: PatchLine[] = []
  let added: PatchLine[] = []
  const flush = (): void => {
    const length = Math.max(removed.length, added.length)
    for (let at = 0; at < length; at += 1) rows.push({ left: removed[at], right: added[at] })
    removed = []
    added = []
  }
  for (const line of lines) {
    if (line.kind === 'del') {
      // An added line before this one belongs to the run that ended.
      if (added.length > 0) flush()
      removed.push(line)
    } else if (line.kind === 'add') {
      added.push(line)
    } else {
      flush()
      rows.push({ left: line, right: line })
    }
  }
  flush()
  return rows
}
