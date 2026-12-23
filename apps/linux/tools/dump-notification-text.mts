// node dump-notification-text.mts
// The words the PR Overview extension uses for the reason and the type of a notification, and which reasons it counts as taking
// part, as JSON on stdout. The Rust tests run it and compare. GIT_ATLAS_EXTENSION points at the extension folder (default: apps/vscode).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../vscode')
const load = (file: string) => import(pathToFileURL(join(extension, 'src/core/pr', file)).href)
const { reasonText, typeText } = await load('format/notification-text.ts')
const { isParticipatingReason } = await load('model/notification-view.ts')

const reasons = ['approval_requested', 'assign', 'author', 'ci_activity', 'comment', 'invitation', 'manual', 'mention', 'review_requested', 'security_alert', 'state_change', 'subscribed', 'team_mention', 'some_new_reason', '']
const types = ['PullRequest', 'Issue', 'CheckSuite', 'Commit', 'Release', 'Discussion', 'Gist', '']

process.stdout.write(JSON.stringify({
  reasons: reasons.map((reason) => ({ reason, text: reasonText(reason), participating: isParticipatingReason(reason) })),
  types: types.map((type) => ({ type, text: typeText(type) })),
}))
