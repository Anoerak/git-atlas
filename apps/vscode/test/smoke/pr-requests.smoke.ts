import assert from 'node:assert/strict'
import { test } from 'node:test'
import { emptyPrData } from '../../src/core/pr/view/empty-data.ts'
import { handleRequest } from '../../src/host/session/handle-request.ts'
import type { HostServices } from '../../src/host/session/handle-request.ts'
import { PinsStore } from '../../src/host/session/pins-store.ts'
import { PrefsStore } from '../../src/host/session/prefs-store.ts'
import type { PullRequests } from '../../src/host/pr/pull-requests.ts'
import type { RepoRegistry } from '../../src/host/repos/repo-registry.ts'
import { answers, recorded } from './vscode-stub.ts'

interface Calls {
  list: string[]
}

// A hub that writes down what it was asked, so the test can check what a request reaches.
function recordingHub(calls: Calls, failMarkRead = false): PullRequests {
  const note = (what: string) => void calls.list.push(what)
  const data = emptyPrData(new Date('2026-12-22T10:00:00Z'))
  return {
    data: () => data,
    store: { refresh: (why: string) => Promise.resolve(note(`prs.refresh ${why}`)) },
    views: { set: (change: unknown) => note(`prs.view ${JSON.stringify(change)}`) },
    notifications: {
      refresh: (why: string) => Promise.resolve(note(`inbox.refresh ${why}`)),
      setView: (change: unknown) => note(`inbox.view ${JSON.stringify(change)}`),
      markRead: (id: string) => (failMarkRead ? Promise.reject(new Error('GitHub said no')) : Promise.resolve(note(`markRead ${id}`))),
      queueDone: (id: string, delay: number) => note(`queueDone ${id} ${delay}`),
      undoDone: (id: string) => note(`undoDone ${id}`),
      markAllRead: () => Promise.resolve(note('markAllRead')),
      mute: (id: string) => Promise.resolve(note(`mute ${id}`)),
    },
    details: {
      page: (repo: string, number: number, parts: string) => Promise.resolve({ asked: `${repo}#${number} ${parts}` }),
      patches: (repo: string, number: number) => Promise.resolve({ asked: `${repo}#${number} patches` }),
    },
  } as unknown as PullRequests
}

function services(pull: PullRequests): HostServices {
  const state = { get: () => undefined, update: () => Promise.resolve() } as never
  const registry = { get: () => undefined, all: () => [] } as unknown as RepoRegistry
  return { registry, prefs: new PrefsStore(state), pins: new PinsStore(state), pull }
}

const ask = (host: HostServices, type: string, params?: unknown) => handleRequest(host, { id: 1, type, params } as never)

test('the pull request page asks the hub for its data', async () => {
  const calls: Calls = { list: [] }
  const data = (await ask(services(recordingHub(calls)), 'prData')) as { pr: { sections: unknown[] } }
  assert.deepEqual(data, emptyPrData(new Date('2026-12-22T10:00:00Z')))
})

test('a filter change reaches the right view and nothing else', async () => {
  const calls: Calls = { list: [] }
  const host = services(recordingHub(calls))
  assert.equal(await ask(host, 'setPrView', { change: { repos: ['lumen-labs/harbor-api'] } }), null)
  assert.equal(await ask(host, 'setInboxView', { change: { unreadOnly: true } }), null)
  assert.deepEqual(calls.list, ['prs.view {"repos":["lumen-labs/harbor-api"]}', 'inbox.view {"unreadOnly":true}'])
})

test('Refresh reads both pages, and Done waits six seconds so Undo has time', async () => {
  const calls: Calls = { list: [] }
  const host = services(recordingHub(calls))
  assert.deepEqual(await ask(host, 'prRun', { action: { kind: 'refresh' } }), { ok: true, message: null })
  assert.deepEqual(await ask(host, 'prRun', { action: { kind: 'markDone', id: 'n1' } }), { ok: true, message: null })
  await ask(host, 'prRun', { action: { kind: 'undoDone', id: 'n1' } })
  assert.deepEqual(calls.list, ['prs.refresh manual', 'inbox.refresh manual', 'queueDone n1 6000', 'undoDone n1'])
})

test('a notification GitHub refuses to mark comes back as a message, not an error', async () => {
  const calls: Calls = { list: [] }
  const host = services(recordingHub(calls, true))
  assert.deepEqual(await ask(host, 'prRun', { action: { kind: 'markRead', id: 'n2' } }), {
    ok: false,
    message: 'Marking the notification as read failed: GitHub said no',
  })
})

test('Mark all as read asks first, and declining leaves GitHub alone', async () => {
  const calls: Calls = { list: [] }
  const host = services(recordingHub(calls))
  answers.confirm.push(false)
  assert.deepEqual(await ask(host, 'prRun', { action: { kind: 'markAllRead' } }), { ok: true, message: null })
  assert.deepEqual(calls.list, [])
  answers.confirm.push(true)
  await ask(host, 'prRun', { action: { kind: 'markAllRead' } })
  assert.deepEqual(calls.list, ['markAllRead'])
})


test('the pull request page asks for its details and its diffs by repository and number', async () => {
  const host = services(recordingHub({ list: [] }))
  assert.deepEqual(await ask(host, 'prDetail', { repo: 'lumen-labs/harbor-api', number: 421, parts: 'both' }), { asked: 'lumen-labs/harbor-api#421 both' })
  assert.deepEqual(await ask(host, 'prPatches', { repo: 'lumen-labs/harbor-api', number: 421 }), { asked: 'lumen-labs/harbor-api#421 patches' })
})

test('Mute reaches the notification store and says what it did', async () => {
  const calls: Calls = { list: [] }
  const result = (await ask(services(recordingHub(calls)), 'prRun', { action: { kind: 'mute', id: 'n7' } })) as { ok: boolean; message: string }
  assert.deepEqual(calls.list, ['mute n7'])
  assert.equal(result.ok, true)
  assert.match(result.message, /Muted/)
})

test('only web addresses are opened from a pull request page', async () => {
  const host = services(recordingHub({ list: [] }))
  recorded.opened.length = 0
  for (const url of ['javascript:alert(1)', 'file:///etc/passwd', 'vscode://x/y', 'data:text/html,hi']) {
    const result = (await ask(host, 'prRun', { action: { kind: 'browser', url } })) as { ok: boolean; message: string }
    assert.deepEqual(result, { ok: false, message: 'Only web addresses can be opened.' })
  }
  assert.deepEqual(recorded.opened, [])
  assert.deepEqual(await ask(host, 'prRun', { action: { kind: 'browser', url: 'https://github.com/lumen-labs/harbor-api/pull/421' } }), { ok: true, message: null })
  assert.deepEqual(recorded.opened, ['https://github.com/lumen-labs/harbor-api/pull/421'])
})
