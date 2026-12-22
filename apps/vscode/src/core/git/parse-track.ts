export interface Track {
  ahead: number
  behind: number
  // The remote branch the local one followed is gone.
  gone: boolean
}

// `%(upstream:track)`: "[ahead 2, behind 1]", "[gone]", or empty when in step.
export function parseTrack(text: string): Track {
  return { ahead: Number(/ahead (\d+)/.exec(text)?.[1] ?? 0), behind: Number(/behind (\d+)/.exec(text)?.[1] ?? 0), gone: /\bgone\b/.test(text) }
}
