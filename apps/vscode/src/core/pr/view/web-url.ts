// What the host may open outside VS Code: web addresses only. A pull request page shows text other people wrote, and its links end up here.
export function isWebUrl(value: string): boolean {
  try {
    const { protocol } = new URL(value)
    return protocol === 'https:' || protocol === 'http:'
  } catch {
    return false
  }
}
