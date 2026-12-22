import assert from 'node:assert/strict'
import { test } from 'node:test'
import { DEFAULT_PREFS } from '../../src/core/model/repo.ts'
import type { Prefs } from '../../src/core/model/repo.ts'
import { DEFAULT_SETTINGS } from '../../src/core/model/settings.ts'
import { handleRequest } from '../../src/host/session/handle-request.ts'
import type { HostServices } from '../../src/host/session/handle-request.ts'
import { PinsStore } from '../../src/host/session/pins-store.ts'
import { PrefsStore } from '../../src/host/session/prefs-store.ts'
import { readSettings } from '../../src/host/settings/read-settings.ts'
import { resetOwnedSettings, writeSetting } from '../../src/host/settings/write-setting.ts'
import type { RepoRegistry } from '../../src/host/repos/repo-registry.ts'
import { answers, configStore } from './vscode-stub.ts'
import { fakePull } from '../pr/fake-pull.ts'

// A workspace state that survives a new PrefsStore, as VS Code's does across a restart.
function memento() {
  const values = new Map<string, unknown>()
  return { get: (key: string) => values.get(key), update: (key: string, value: unknown) => Promise.resolve(void values.set(key, value)) } as never
}

function services(state = memento(), open: string[] = []): HostServices {
  const registry = { get: (id: string) => (open.includes(id) ? {} : undefined), all: () => open.map((id) => ({ id })) } as unknown as RepoRegistry
  return { registry, prefs: new PrefsStore(state), pins: new PinsStore(state), pull: fakePull() }
}

const reset = () => {
  configStore.global.clear()
  configStore.workspace.clear()
}

test('the settings start at their defaults and follow what is written', async () => {
  reset()
  assert.deepEqual(readSettings(), DEFAULT_SETTINGS)
  await writeSetting({ key: 'pageSize', value: 200 })
  await writeSetting({ key: 'fetchOnPull', value: true })
  await writeSetting({ key: 'columns', value: ['hash', 'author'] })
  const read = readSettings()
  assert.equal(read.pageSize, 200)
  assert.equal(read.fetchOnPull, true)
  assert.deepEqual(read.columns, ['author', 'hash'])
})

test('a setting is written where it is already overridden', async () => {
  reset()
  configStore.workspace.set('gitAtlas.avatars.gravatar', false)
  await writeSetting({ key: 'gravatar', value: true })
  assert.equal(configStore.workspace.get('gitAtlas.avatars.gravatar'), true)
  assert.equal(configStore.global.has('gitAtlas.avatars.gravatar'), false)
  await writeSetting({ key: 'statusBar', value: false })
  assert.equal(configStore.global.get('gitAtlas.statusBar.enabled'), false)
})

test('automatic fetch set to all reads as on', () => {
  reset()
  configStore.global.set('git.autofetch', 'all')
  assert.equal(readSettings().autofetch, true)
})

test('reset clears the Git Atlas settings in both places and leaves the git ones alone', async () => {
  reset()
  configStore.global.set('gitAtlas.graph.pageSize', 100)
  configStore.workspace.set('gitAtlas.graph.dates', 'absolute')
  configStore.global.set('git.autoStash', true)
  await resetOwnedSettings()
  assert.equal(configStore.global.size + configStore.workspace.size, 1)
  assert.equal(readSettings().autoStash, true)
  assert.equal(readSettings().pageSize, DEFAULT_SETTINGS.pageSize)
})

test('a page holding an older copy of the preferences cannot undo the repository the user picked', async () => {
  const hosted = services(memento(), ['/a', '/b'])
  await handleRequest(hosted, { id: 1, type: 'selectRepo', params: { repo: '/b' } })
  const stale: Prefs = { ...DEFAULT_PREFS, repo: '/a', startRepo: '/a', refsFoldBelow: 900 }
  await handleRequest(hosted, { id: 2, type: 'savePrefs', params: { prefs: stale } })
  const saved = hosted.prefs.get()
  assert.equal(saved.repo, '/b')
  assert.equal(saved.startRepo, null)
  assert.equal(saved.refsFoldBelow, 900)
})

test('the last repository and the start repository survive a restart', async () => {
  const state = memento()
  const first = services(state, ['/a', '/b'])
  await first.prefs.choose('/b')
  await first.prefs.setStart('/a')
  const restarted = new PrefsStore(state)
  assert.equal(restarted.get().repo, '/b')
  assert.equal(restarted.get().startRepo, '/a')
})

test('the start repository applies once, when it is open, unless the user picks another first', async () => {
  const state = memento()
  const seed = new PrefsStore(state)
  await seed.setStart('/a')
  await seed.choose('/b')
  // A new session: the start repository is not open yet, then it is.
  const session = new PrefsStore(state)
  const open = new Set<string>(['/b'])
  await session.applyStart((id) => open.has(id))
  assert.equal(session.get().repo, '/b')
  open.add('/a')
  await session.applyStart((id) => open.has(id))
  assert.equal(session.get().repo, '/a')
  await session.choose('/b')
  await session.applyStart((id) => open.has(id))
  assert.equal(session.get().repo, '/b')
})

test('choosing a repository before the start one is found cancels the start', async () => {
  const state = memento()
  await new PrefsStore(state).setStart('/a')
  const session = new PrefsStore(state)
  await session.choose('/b')
  await session.applyStart(() => true)
  assert.equal(session.get().repo, '/b')
})

test('resetting the settings asks first and keeps the repository and the picked branches', async () => {
  reset()
  const hosted = services(memento(), ['/a'])
  await hosted.prefs.choose('/a')
  await hosted.prefs.set({ ...hosted.prefs.get(), refsCollapsed: true, refsFoldBelow: 800, filter: { branches: ['main'], remotes: false, tags: false, stashes: false }, startRepo: '/a' })
  configStore.global.set('gitAtlas.graph.pageSize', 100)
  answers.confirm.push(false)
  assert.equal(await handleRequest(hosted, { id: 1, type: 'resetSettings', params: {} }), null)
  assert.equal(configStore.global.get('gitAtlas.graph.pageSize'), 100)
  answers.confirm.push(true)
  const prefs = (await handleRequest(hosted, { id: 2, type: 'resetSettings', params: {} })) as Prefs
  assert.equal(configStore.global.has('gitAtlas.graph.pageSize'), false)
  assert.equal(prefs.repo, '/a')
  assert.deepEqual(prefs.filter, { branches: ['main'], remotes: true, tags: true, stashes: true, firstParent: false })
  assert.equal(prefs.refsCollapsed, null)
  assert.equal(prefs.refsFoldBelow, DEFAULT_PREFS.refsFoldBelow)
  assert.equal(prefs.startRepo, null)
})

test('a number sent for a setting is kept inside its limits', async () => {
  reset()
  await handleRequest(services(), { id: 1, type: 'setSetting', params: { change: { key: 'pageSize', value: 99999 } } })
  await handleRequest(services(), { id: 2, type: 'setSetting', params: { change: { key: 'autofetchPeriod', value: 1 } } })
  assert.equal(readSettings().pageSize, 5000)
  assert.equal(readSettings().autofetchPeriod, 10)
})
