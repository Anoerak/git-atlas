const REASON = /^(fatal|error): /
const NOISE = /^(hint|remote|warning): |^(From|To) /
// Colour and cursor sequences, and window titles: hooks print them even when nothing is watching.
const ANSI = /\u001b(?:\[[0-?]*[ -/]*[@-~]|\][^\u0007\u001b]*(?:\u0007|\u001b\\)|[@-_])/g
// A line with a letter or a digit says something; a box border or a rule does not.
const SAYS_SOMETHING = /[\p{L}\p{N}]/u
const TAIL_LINES = 6
const LONG_OUTPUT = 10

// What a person would have seen in a terminal: no escape codes, and only the last version of a line that was redrawn.
export function cleanOutput(text: string): string {
  return text
    .replace(ANSI, '')
    .replace(/\r\n/g, '\n')
    .split('\n')
    .map((line) => (line.split('\r').findLast((part) => part !== '') ?? '').trimEnd())
    .join('\n')
    .trim()
}

// The line that says what went wrong. Git prints fetch output and hints around it, and puts it last.
// "error: Your local changes ... would be overwritten by merge:" is followed by indented file names; keep them.
//
// A hook that fails prints its own report with no "error:" line, often framed in a box and long. The first line
// is then a border, so the end of the output is what says why it stopped.
export function gitMessage(raw: string): string {
  const text = cleanOutput(raw)
  const lines = text.split('\n')
  const reason = lines.findIndex((line) => REASON.test(line))
  const said = lines.filter((line) => SAYS_SOMETHING.test(line))
  const first = lines.find((line) => line.trim() !== '' && !NOISE.test(line)) ?? ''
  const framed = first !== '' && !SAYS_SOMETHING.test(first)
  if (reason < 0 && said.length > 0 && (framed || said.length > LONG_OUTPUT)) return said.slice(-TAIL_LINES).map((line) => line.trim()).join('\n')
  const start = reason >= 0 ? reason : Math.max(0, lines.findIndex((line) => line.trim() !== '' && !NOISE.test(line)))
  const [head = '', ...rest] = lines.slice(start)
  if (!head.endsWith(':')) return head
  const items = []
  for (const line of rest) {
    if (!/^\s+\S/.test(line)) break
    items.push(line.trim())
  }
  return items.length > 0 ? `${head} ${items.join(' ')}` : head
}

// Errors from the built-in git extension say "Failed to execute git" and keep the reason in `stderr`.
export function stderrOf(error: unknown): string {
  const stderr = (error as { stderr?: unknown } | null)?.stderr
  return typeof stderr === 'string' ? stderr : ''
}
