import { splitRemote } from '../git/parse-refs.ts'

// The local name of the main branch: "main" for origin/main, and a local branch name as it is.
export function baseNameOf(base: string | null, remoteNames: string[]): string | null {
  if (!base) return null
  return splitRemote(base, remoteNames)?.branch ?? base
}
