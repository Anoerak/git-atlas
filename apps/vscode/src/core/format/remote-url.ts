// Turns a git remote URL into the web URL of one commit, for GitHub-style hosts.
export function commitUrl(remoteUrl: string, hash: string): string | null {
  const parsed = parseRemote(remoteUrl.trim())
  if (!parsed) return null
  const { host, path } = parsed
  const lower = host.toLowerCase()
  const segment = lower.includes('gitlab') ? '-/commit' : lower.includes('bitbucket') ? 'commits' : 'commit'
  return `https://${host}/${path}/${segment}/${hash}`
}

function parseRemote(url: string): { host: string; path: string } | null {
  const scp = /^(?:[^@/]+@)?([^:/]+):(?!\/\/)(.+?)(?:\.git)?\/?$/.exec(url)
  if (scp?.[1] && scp[2] && !/^[a-z][a-z0-9+.-]*:\/\//i.test(url)) return { host: scp[1], path: scp[2] }
  const web = /^(?:https?|ssh|git):\/\/(?:[^@/]+@)?([^/:]+)(?::\d+)?\/(.+?)(?:\.git)?\/?$/i.exec(url)
  return web?.[1] && web[2] ? { host: web[1], path: web[2] } : null
}
