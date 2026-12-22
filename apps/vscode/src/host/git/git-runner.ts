import { spawn } from 'node:child_process'
import { cleanOutput, gitMessage } from './git-message.ts'

const MAX_OUTPUT_BYTES = 64 * 1024 * 1024
const DEFAULT_TIMEOUT_MS = 60_000

export class GitError extends Error {
  readonly stderr: string
  readonly stdout: string
  readonly code: number | null

  constructor(args: string[], stderr: string, code: number | null, stdout = '') {
    super(gitMessage(stderr) || gitMessage(stdout) || `git ${args[0] ?? ''} failed`)
    this.stderr = stderr
    this.stdout = stdout
    this.code = code
  }

  // Everything git and its hooks printed, as a terminal would have shown it.
  get output(): string {
    return cleanOutput([this.stderr, this.stdout].filter((part) => part.trim() !== '').join('\n'))
  }

  // Merge, rebase, cherry-pick, revert and stash report conflicts on stdout with a non-zero exit.
  get isConflict(): boolean {
    return /CONFLICT|Automatic merge failed|could not apply|conflicts? /i.test(`${this.stdout}\n${this.stderr}`)
  }
}

export interface RunOptions {
  stdin?: string
  // 0 disables the timeout, for operations that wait on the network or a hook.
  timeoutMs?: number
  // Added to the environment of this one command, such as the author of a commit.
  env?: Record<string, string>
}

export interface GitRunner {
  readonly cwd: string
  // The program that runs the commands, for scripts that call git again.
  readonly binary: string
  run(args: string[], options?: RunOptions): Promise<string>
  // Resolves to null instead of throwing, for probes where failure is an answer.
  probe(args: string[]): Promise<string | null>
}

export function createGitRunner(binary: string, cwd: string, extraEnv: Record<string, string | undefined> = {}): GitRunner {
  const env = { ...process.env, ...extraEnv, GIT_OPTIONAL_LOCKS: '0', GIT_EDITOR: 'true', GIT_TERMINAL_PROMPT: '0' }

  function run(args: string[], options: RunOptions = {}): Promise<string> {
    return new Promise((resolve, reject) => {
      const child = spawn(binary, args, { cwd, env: options.env ? { ...env, ...options.env } : env, windowsHide: true })
      const out: Buffer[] = []
      const err: Buffer[] = []
      let size = 0
      const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS
      const timer = timeoutMs > 0 ? setTimeout(() => child.kill(), timeoutMs) : undefined

      child.stdout.on('data', (chunk: Buffer) => {
        size += chunk.length
        if (size > MAX_OUTPUT_BYTES) child.kill()
        else out.push(chunk)
      })
      child.stderr.on('data', (chunk: Buffer) => err.push(chunk))
      child.on('error', (error) => {
        clearTimeout(timer)
        reject(error)
      })
      child.on('close', (code) => {
        clearTimeout(timer)
        const stdout = Buffer.concat(out).toString('utf8')
        if (code === 0) resolve(stdout)
        else reject(new GitError(args, Buffer.concat(err).toString('utf8'), code, stdout))
      })
      if (options.stdin !== undefined) child.stdin.end(options.stdin)
      else child.stdin.end()
    })
  }

  return { cwd, binary, run, probe: (args) => run(args).then((text) => text, () => null) }
}
