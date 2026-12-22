export interface RemoteRef {
  host: string
  owner: string
  name: string
}

const NAME_CHARS = '[A-Za-z0-9_.-]+'
// A dot is required so Windows drive paths such as C:/repo never read as a host.
const HOST_CHARS = '[A-Za-z0-9-]+(?:\\.[A-Za-z0-9-]+)+'

// git@host:owner/name.git, host:owner/name
const SCP_LIKE = new RegExp(`^(?:[^@\\s/:]+@)?(${HOST_CHARS}):(?!//)/?(${NAME_CHARS})/(${NAME_CHARS}?)(?:\\.git)?/?$`)

// https://host/owner/name, ssh://git@host:22/owner/name, git://host/owner/name
const URL_LIKE = new RegExp(
  `^(?:https?|ssh|git|git\\+ssh|ssh\\+git)://(?:[^@\\s/]+@)?(${HOST_CHARS})(?::\\d+)?/(${NAME_CHARS})/(${NAME_CHARS}?)(?:\\.git)?/?$`,
)

const HOST_ALIASES: Record<string, string> = {
  'ssh.github.com': 'github.com',
  'www.github.com': 'github.com',
}

export function normalizeRemoteHost(host: string): string {
  const lower = host.toLowerCase()
  return HOST_ALIASES[lower] ?? lower
}

export function parseRemoteUrl(url: string): RemoteRef | undefined {
  const text = url.trim()
  const match = URL_LIKE.exec(text) ?? SCP_LIKE.exec(text)
  const [, host, owner, name] = match ?? []
  if (!host || !owner || !name) return undefined
  return { host: normalizeRemoteHost(host), owner, name }
}
