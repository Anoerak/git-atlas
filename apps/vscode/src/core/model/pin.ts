// A commit set aside to come back to; kept on this machine per repository and never written to git.
export interface Pin {
  hash: string
  // The subject when it was pinned, so the entry still reads well if the commit is gone.
  subject: string
  note: string
  time: number
}
