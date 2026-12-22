import { logLine } from '../ui/output-log.ts'

export type LogFn = (message: string) => void

// The pull request code writes to the Git Atlas output, marked so its lines can be told apart.
export const prLog: LogFn = (message) => logLine(`Pull requests: ${message}`)
