import assert from 'node:assert/strict'
import { beforeEach, test } from 'node:test'
import { generateCommitMessage } from '../../src/host/copilot/generate-message.ts'
import { handlePick } from '../../src/host/session/pick-handlers.ts'
import type { RepoRegistry } from '../../src/host/repos/repo-registry.ts'
import { createFixture } from './harness.ts'
import type { Fixture } from './harness.ts'
import { answers, configStore, fakeModel, lmScript, recorded } from './vscode-stub.ts'

const CONFIRM_KEY = 'gitAtlas.commitMessage.confirmBeforeSending'

beforeEach(() => {
  Object.assign(lmScript, { models: [fakeModel('gpt-4.1')], reply: 'Add the limiter', prompts: [], used: [], cancel: false })
  Object.assign(answers, { choices: [], picks: [] })
  recorded.dialogs.length = 0
  configStore.global.clear()
  configStore.workspace.clear()
})

function stage(fx: Fixture, path: string, text: string): void {
  fx.write(path, text)
  fx.git('add', '--', path)
}

test('copilot: writes a message from the staged diff, the branch and the recent subjects', async () => {
  const fx = createFixture()
  stage(fx, 'src/limiter.ts', 'export const limit = 10\n')
  lmScript.reply = '```\nAdd the limiter module\n\nIt caps requests per key.\n```'
  const result = await generateCommitMessage(fx.repo.git, false)
  assert.deepEqual(result, { text: 'Add the limiter module\n\nIt caps requests per key.', error: null })
  const prompt = lmScript.prompts[0]!
  assert.match(prompt, /\+export const limit = 10/)
  assert.match(prompt, /Branch: main/)
  assert.match(prompt, /- Initial commit/)
  assert.match(prompt, /A src\/limiter\.ts/)
  assert.equal(recorded.dialogs[0]?.message, 'Send the staged changes to Copilot?')
  assert.match(recorded.dialogs[0]?.detail ?? '', /1 staged file/)
})

test('copilot: secrets and lock files are never sent and the consent says so', async () => {
  const fx = createFixture()
  stage(fx, 'src/a.ts', 'export const a = 1\n')
  stage(fx, '.env', 'API_KEY=hunter2\n')
  stage(fx, 'package-lock.json', '{"lock":"file"}\n')
  const result = await generateCommitMessage(fx.repo.git, false)
  assert.equal(result.error, null)
  const prompt = lmScript.prompts[0]!
  assert.ok(!prompt.includes('hunter2'), 'the secret reached the prompt')
  assert.ok(!prompt.includes('"lock":"file"'))
  assert.match(prompt, /A \.env \(changes not shown\)/)
  assert.match(recorded.dialogs[0]?.detail ?? '', /2 files left out: lock files, minified files and files that may hold secrets/)
})

test('copilot: when everything staged is left out, nothing is asked or sent', async () => {
  const fx = createFixture()
  stage(fx, '.env', 'API_KEY=hunter2\n')
  const result = await generateCommitMessage(fx.repo.git, false)
  assert.equal(result.text, null)
  assert.match(result.error ?? '', /does not send files that may hold secrets, and that is all that is staged\. Write this message yourself/)
  assert.equal(lmScript.prompts.length, 0)
  assert.equal(recorded.dialogs.length, 0)
})

test('copilot: with nothing staged it says so', async () => {
  const fx = createFixture()
  fx.write('loose.txt', 'unstaged\n')
  const result = await generateCommitMessage(fx.repo.git, false)
  assert.match(result.error ?? '', /Nothing is staged/)
})

test('copilot: a dismissed question sends nothing and reports no error', async () => {
  const fx = createFixture()
  stage(fx, 'a.txt', 'a\n')
  answers.choices = [null]
  assert.deepEqual(await generateCommitMessage(fx.repo.git, false), { text: null, error: null })
  assert.equal(lmScript.prompts.length, 0)
})

test('copilot: "do not ask again" is remembered and the next request goes straight through', async () => {
  const fx = createFixture()
  stage(fx, 'a.txt', 'a\n')
  answers.choices = ['Send, and do not ask again']
  assert.equal((await generateCommitMessage(fx.repo.git, false)).error, null)
  assert.equal(configStore.global.get(CONFIRM_KEY), false)
  assert.equal(recorded.dialogs.length, 1)
  assert.equal((await generateCommitMessage(fx.repo.git, false)).error, null)
  assert.equal(recorded.dialogs.length, 1, 'it asked again')
  assert.equal(lmScript.prompts.length, 2)
})

test('copilot: switched off in the settings, it does nothing', async () => {
  const fx = createFixture()
  stage(fx, 'a.txt', 'a\n')
  configStore.global.set('gitAtlas.commitMessage.enabled', false)
  assert.match((await generateCommitMessage(fx.repo.git, false)).error ?? '', /switched off/)
  assert.equal(lmScript.prompts.length, 0)
})

test('copilot: no Copilot, and a model that is not offered, are explained', async () => {
  const fx = createFixture()
  stage(fx, 'a.txt', 'a\n')
  lmScript.models = []
  assert.match((await generateCommitMessage(fx.repo.git, false)).error ?? '', /Copilot is not available/)
  lmScript.models = [fakeModel('gpt-4.1'), fakeModel('gpt-5-mini')]
  configStore.global.set('gitAtlas.commitMessage.model', 'o9')
  assert.match((await generateCommitMessage(fx.repo.git, false)).error ?? '', /"o9" is not available\. Choose one of: gpt-4\.1, gpt-5-mini/)
})

test('copilot: the model from the settings is the one asked', async () => {
  const fx = createFixture()
  stage(fx, 'a.txt', 'a\n')
  lmScript.models = [fakeModel('gpt-4.1'), fakeModel('gpt-5-mini')]
  configStore.global.set('gitAtlas.commitMessage.model', 'gpt-5-mini')
  await generateCommitMessage(fx.repo.git, false)
  assert.deepEqual(lmScript.used, ['gpt-5-mini'])
  configStore.global.delete('gitAtlas.commitMessage.model')
  await generateCommitMessage(fx.repo.git, false)
  assert.deepEqual(lmScript.used, ['gpt-5-mini', 'gpt-4.1'])
})

test('copilot: errors from the model and a cancelled request become messages, not exceptions', async () => {
  const fx = createFixture()
  stage(fx, 'a.txt', 'a\n')
  const { LanguageModelError } = await import('./vscode-stub.ts')
  lmScript.reply = LanguageModelError.NoPermissions()
  assert.match((await generateCommitMessage(fx.repo.git, false)).error ?? '', /not allowed to use Copilot/)
  lmScript.reply = LanguageModelError.Blocked()
  assert.match((await generateCommitMessage(fx.repo.git, false)).error ?? '', /blocked/)
  lmScript.reply = new Error('socket hang up')
  assert.equal((await generateCommitMessage(fx.repo.git, false)).error, 'socket hang up')
  lmScript.reply = '   '
  assert.match((await generateCommitMessage(fx.repo.git, false)).error ?? '', /empty message/)
  lmScript.reply = 'Add a'
  lmScript.cancel = true
  assert.deepEqual(await generateCommitMessage(fx.repo.git, false), { text: null, error: null })
})

test('copilot: amending describes the whole commit and quotes its current message', async () => {
  const fx = createFixture()
  fx.commit('a.txt', 'one\n', 'Add a')
  stage(fx, 'a.txt', 'two\n')
  const result = await generateCommitMessage(fx.repo.git, true)
  assert.equal(result.error, null)
  const prompt = lmScript.prompts[0]!
  assert.match(prompt, /being amended plus anything newly staged\. Its current message is:\nAdd a/)
  assert.match(prompt, /\+two/)
  assert.ok(!prompt.includes('+one'))
})

test('copilot: a very large diff is cut to the budget and says how much was left', async () => {
  const fx = createFixture()
  stage(fx, 'big.txt', `${'line of text\n'.repeat(40_000)}`)
  for (let i = 0; i < 12; i++) stage(fx, `more-${i}.txt`, `${'filler line\n'.repeat(900)}`)
  await generateCommitMessage(fx.repo.git, false)
  const prompt = lmScript.prompts[0]!
  assert.ok(prompt.length < 60_000, `prompt is ${prompt.length} characters`)
  assert.match(prompt, /more characters of this file are not shown/)
  assert.match(prompt, /\d+ more files are not shown/)
})

test('copilot: file names with glob characters are read literally', async () => {
  const fx = createFixture()
  stage(fx, 'pages/[id].ts', 'export const page = 1\n')
  stage(fx, 'pages/other.ts', 'export const other = 2\n')
  await generateCommitMessage(fx.repo.git, false)
  const prompt = lmScript.prompts[0]!
  assert.match(prompt, /\+export const page = 1/)
  assert.match(prompt, /\+export const other = 2/)
})

test('copilot: the model picker lists what Copilot offers, with Automatic first', async () => {
  lmScript.models = [fakeModel('gpt-4.1'), fakeModel('gpt-5-mini')]
  const registry = { all: () => [] } as unknown as RepoRegistry
  // The separator is an item of the list too: Automatic, the separator, then the models.
  answers.picks = [3]
  assert.equal(await handlePick(registry, '', { kind: 'copilotModel' }), 'gpt-5-mini')
  answers.picks = [0]
  assert.equal(await handlePick(registry, '', { kind: 'copilotModel' }), '')
  answers.picks = []
  assert.equal(await handlePick(registry, '', { kind: 'copilotModel' }), null)
})
