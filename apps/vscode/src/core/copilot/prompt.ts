// A character budget stands in for tokens: about three characters of code make a token, so these leave the model room to answer.
export const PATCH_BUDGET = 48_000
export const PATCH_PER_FILE = 6_000
export const RECENT_SUBJECTS = 12

export interface FilePatch {
  // What follows "diff --git " on its first line, such as "a/src/x.ts b/src/x.ts".
  header: string
  patch: string
}

export interface FittedPatches {
  text: string
  shown: number
  omitted: number
}

export interface PromptInput {
  branch: string | null
  recent: string[]
  // One line per staged file, such as "M src/x.ts"; a file that is left out is marked.
  files: string[]
  patches: FittedPatches
  // The message of the commit being amended; null for a new commit.
  amending: string | null
}

const SPLIT = /^diff --git /m

// The output of `git diff` as one entry per file.
export function splitPatch(output: string): FilePatch[] {
  return output
    .split(SPLIT)
    .filter((part) => part.trim() !== '')
    .map((part) => ({ header: part.split('\n', 1)[0] ?? '', patch: `diff --git ${part}`.replace(/\n+$/, '') }))
}

// Keeps whole files while they fit, cuts a very long one, and counts what did not fit.
export function fitPatches(patches: FilePatch[], budget = PATCH_BUDGET, perFile = PATCH_PER_FILE): FittedPatches {
  const parts: string[] = []
  let used = 0
  for (const { patch } of patches) {
    const cut = patch.length > perFile ? `${patch.slice(0, perFile)}\n... (${patch.length - perFile} more characters of this file are not shown)` : patch
    if (parts.length > 0 && used + cut.length > budget) break
    parts.push(cut)
    used += cut.length
  }
  return { text: parts.join('\n'), shown: parts.length, omitted: patches.length - parts.length }
}

const RULES = [
  'You write the commit message for the changes below.',
  'Reply with the commit message only: no quotes, no code fences and no explanation.',
  'The first line is a summary in the imperative mood, at most 72 characters, without a final period.',
  'Add a body, wrapped at 72 characters and separated by a blank line, only when the change needs its reason explained.',
  'Say what the change does for someone reading the history, not which files it touches.',
  'When the recent commits follow a convention, such as Conventional Commits, follow it too.',
]

export function buildCommitPrompt(input: PromptInput): string {
  const lines = [...RULES, '']
  if (input.amending !== null) lines.push('These changes are the commit being amended plus anything newly staged. Its current message is:', input.amending, '')
  if (input.branch) lines.push(`Branch: ${input.branch}`)
  if (input.recent.length > 0) lines.push('Recent commit subjects:', ...input.recent.map((subject) => `- ${subject}`))
  lines.push('', `Files (${input.files.length}):`, ...input.files, '', 'Diff:', input.patches.text)
  if (input.patches.omitted > 0) lines.push(`(${input.patches.omitted} more ${input.patches.omitted === 1 ? 'file is' : 'files are'} not shown)`)
  return lines.join('\n')
}

const FENCE = /^```[\w-]*\n([\s\S]*?)\n?```$/
const LABEL = /^(commit message|message)\s*:\s*/i

// Models sometimes wrap the message in a fence or quotes, or label it; the commit gets the message alone.
export function cleanMessage(reply: string): string {
  let text = reply.replace(/\r\n/g, '\n').trim()
  const fenced = FENCE.exec(text)
  if (fenced) text = fenced[1]!.trim()
  text = text.replace(LABEL, '')
  if (/^(["'`]).*\1$/s.test(text) && !text.includes('\n')) text = text.slice(1, -1)
  return text
    .split('\n')
    .map((line) => line.replace(/\s+$/, ''))
    .join('\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim()
}
