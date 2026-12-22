import { createHash } from 'node:crypto'

// Gravatar looks pictures up by the SHA-256 of the trimmed, lower-cased address, so the address itself never leaves the machine.
export function avatarKey(email: string): string {
  const normalised = email.trim().toLowerCase()
  return normalised.includes('@') ? createHash('sha256').update(normalised).digest('hex') : ''
}
