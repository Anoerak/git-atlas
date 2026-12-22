import type { StashRecord } from '../model/ref.ts'

const FIELD = '\x1f'

export const STASH_FORMAT = ['%H', '%P', '%gd', '%gs', '%ct'].join('%x1f')

export function parseStashes(output: string): StashRecord[] {
  const stashes: StashRecord[] = []
  for (const line of output.split('\n')) {
    const [hash, parents, ref, message, time] = line.split(FIELD)
    const base = parents?.split(' ')[0]
    if (!hash || !ref || !base) continue
    stashes.push({ ref, hash, base, message: message ?? '', time: Number(time) || 0 })
  }
  return stashes
}
