import * as vscode from 'vscode'
import { leftOutText } from '../../core/copilot/left-out.ts'
import { PATCH_BUDGET, buildCommitPrompt, cleanMessage, fitPatches } from '../../core/copilot/prompt.ts'
import type { CommitMessageResult } from '../../core/protocol/messages.ts'
import type { GitRunner } from '../git/git-runner.ts'
import { readSettings } from '../settings/read-settings.ts'
import { writeSetting } from '../settings/write-setting.ts'
import { choose } from '../ui/prompts.ts'
import { readStagedChanges } from './staged-changes.ts'
import type { StagedChanges } from './staged-changes.ts'

// Characters of code per token is about three; this leaves the model room for the answer and the rules.
const CHARS_PER_TOKEN = 2.5
const SEND = 'Send'
const SEND_ALWAYS = 'Send, and do not ask again'

const failure = (error: string): CommitMessageResult => ({ text: null, error })
const CANCELLED: CommitMessageResult = { text: null, error: null }

const plural = (count: number, word: string): string => `${count} ${word}${count === 1 ? '' : 's'}`

function consentDetail(changes: StagedChanges, chars: number, shown: number): string {
  const lines = [
    'Git Atlas sends these to a GitHub Copilot model to write the message:',
    `- the changes of ${plural(shown, 'staged file')} (about ${Math.max(1, Math.round(chars / 1024))} KB)`,
    `- the subjects of your last ${plural(changes.recent.length, 'commit')}`,
  ]
  if (changes.leftOut.length > 0) lines.push('', `${plural(changes.leftOut.length, 'file')} left out: ${leftOutText(changes.leftOut.map((entry) => entry.reason))}.`)
  lines.push('', 'Nothing else leaves your computer.')
  return lines.join('\n')
}

function describeError(error: unknown): string {
  if (error instanceof vscode.LanguageModelError) {
    if (error.code === 'NoPermissions') return 'Git Atlas was not allowed to use Copilot. Allow it when VS Code asks, and check that your Copilot subscription is active.'
    if (error.code === 'Blocked') return 'Copilot is blocked for now, by a limit or by your organization. Try again later.'
    if (error.code === 'NotFound') return 'That Copilot model is not available. Choose another one in the Git Atlas settings.'
  }
  return error instanceof Error ? error.message : String(error)
}

async function selectModel(wanted: string): Promise<{ model: vscode.LanguageModelChat } | { error: string }> {
  const models = await vscode.lm.selectChatModels({ vendor: 'copilot' })
  if (models.length === 0) return { error: 'GitHub Copilot is not available. Sign in to Copilot in VS Code, or switch off the commit message button in the Git Atlas settings.' }
  if (wanted === '') return { model: models[0]! }
  const match = models.find((model) => model.family === wanted || model.id === wanted)
  if (match) return { model: match }
  return { error: `The Copilot model "${wanted}" is not available. Choose one of: ${[...new Set(models.map((model) => model.family))].join(', ')}.` }
}

async function ask(model: vscode.LanguageModelChat, prompt: string): Promise<string | null> {
  return vscode.window.withProgress({ location: vscode.ProgressLocation.Notification, title: 'Git Atlas: writing the commit message with Copilot', cancellable: true }, async (_progress, token) => {
    const response = await model.sendRequest([vscode.LanguageModelChatMessage.User(prompt)], { justification: 'Git Atlas writes a commit message from the staged changes.' }, token)
    let text = ''
    for await (const chunk of response.text) text += chunk
    return token.isCancellationRequested ? null : text
  })
}

// Writes a commit message for what is staged. Only the diff and a few subjects leave the computer, and only after the user agreed.
export async function generateCommitMessage(git: GitRunner, amend: boolean): Promise<CommitMessageResult> {
  const settings = readSettings()
  if (!settings.copilotMessages) return failure('Copilot commit messages are switched off in the Git Atlas settings.')
  const changes = await readStagedChanges(git, amend)
  if (changes.files.length === 0) return failure(amend ? 'This commit has no changes to describe.' : 'Nothing is staged. Stage some changes first.')
  if (changes.patches.length === 0) return failure(`Git Atlas does not send ${leftOutText(changes.leftOut.map((entry) => entry.reason))}, and that is all that is staged. Write this message yourself.`)

  const picked = await selectModel(settings.copilotModel)
  if ('error' in picked) return failure(picked.error)
  const { model } = picked
  const patches = fitPatches(changes.patches, Math.min(PATCH_BUDGET, Math.floor(model.maxInputTokens * CHARS_PER_TOKEN)))

  if (settings.copilotConfirm) {
    const answer = await choose('Send the staged changes to Copilot?', consentDetail(changes, patches.text.length, patches.shown), [SEND, SEND_ALWAYS])
    if (answer === undefined) return CANCELLED
    if (answer === SEND_ALWAYS) await writeSetting({ key: 'copilotConfirm', value: false })
  }

  const files = [...changes.included.map((file) => `${file.status} ${file.path}`), ...changes.leftOut.map((entry) => `${entry.file.status} ${entry.file.path} (changes not shown)`)]
  const prompt = buildCommitPrompt({ branch: changes.branch, recent: changes.recent, files, patches, amending: changes.amending })
  try {
    const reply = await ask(model, prompt)
    if (reply === null) return CANCELLED
    const text = cleanMessage(reply)
    return text === '' ? failure('Copilot returned an empty message. Try again.') : { text, error: null }
  } catch (error) {
    return failure(describeError(error))
  }
}
