import { request } from '../rpc.ts'
import { state } from '../state/store.ts'
import { changeSetting } from './settings.ts'
import { showNotice } from './notices.ts'

export type TagRow = 'prRepos' | 'prExclude' | 'prOrgs'

const TAGS: Record<TagRow, { prompt: string; placeHolder: string; pattern: RegExp; invalid: string }> = {
  prRepos: { prompt: 'Repository to watch', placeHolder: 'owner/name', pattern: /^[\w.-]+\/[\w.-]+$/, invalid: 'is not an owner/name repository' },
  prExclude: { prompt: 'Repository to hide', placeHolder: 'owner/name, or owner/*-archive', pattern: /^[\w.*-]+\/[\w.*-]+$/, invalid: 'is not an owner/name repository or pattern' },
  prOrgs: { prompt: 'Organization', placeHolder: 'name', pattern: /^[\w.-]+$/, invalid: 'is not an organization name' },
}

export const isTagRow = (id: string): id is TagRow => id in TAGS

// A name to add to one of the lists. Nothing happens when the box is dismissed or the name is already there.
export async function addTag(id: TagRow): Promise<void> {
  const tag = TAGS[id]
  const answer = await request('pick', { repo: state.repo ?? '', request: { kind: 'text', prompt: tag.prompt, value: '', placeHolder: tag.placeHolder } })
  const name = typeof answer === 'string' ? answer.trim() : ''
  if (name === '') return
  if (!tag.pattern.test(name)) return showNotice('error', `"${name}" ${tag.invalid}.`)
  const current = state.settings[id]
  if (current.some((item) => item.toLowerCase() === name.toLowerCase())) return showNotice('info', `${name} is already in the list.`)
  await changeSetting({ key: id, value: [...current, name] })
}

export const setTags = (id: TagRow, value: string[]): Promise<void> => changeSetting({ key: id, value })

// The host is Auto (the empty text), github.com, or a host of the user's own.
export const hostChoice = (host: string): 'auto' | 'github.com' | 'custom' => (host === '' ? 'auto' : host === 'github.com' ? 'github.com' : 'custom')

export async function chooseHost(choice: string): Promise<void> {
  if (choice === 'auto') return changeSetting({ key: 'prHost', value: '' })
  if (choice === 'github.com') return changeSetting({ key: 'prHost', value: 'github.com' })
  const current = state.settings.prHost
  const answer = await request('pick', { repo: state.repo ?? '', request: { kind: 'text', prompt: 'GitHub host', value: hostChoice(current) === 'custom' ? current : '', placeHolder: 'github.mycompany.com' } })
  const host = typeof answer === 'string' ? answer.trim() : ''
  if (host !== '') await changeSetting({ key: 'prHost', value: host })
}

// The order of the sections is kept; a section that is switched on goes to the end.
export function chooseSections(next: string[]): Promise<void> {
  const current = state.settings.prSections
  const kept = current.filter((id) => next.includes(id))
  const added = next.filter((id) => !current.includes(id as never))
  return changeSetting({ key: 'prSections', value: [...kept, ...added] as typeof current })
}
