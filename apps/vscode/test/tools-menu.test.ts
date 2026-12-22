import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { toolsMenu } from '../src/core/menu/tools-menu.ts'

const ROOT = join(import.meta.dirname, '..')
const manifest = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8')) as { contributes: { commands: { command: string; title: string }[] } }

test('the tools menu offers undo, as a confirmed action, the reflog dialog and branch health', () => {
  const items = toolsMenu()
  assert.deepEqual(items[0]?.command, { type: 'run', action: { kind: 'undo' } })
  assert.deepEqual(items.find((item) => item.label.startsWith('Reflog'))?.command, { type: 'tool', tool: 'reflog' })
  assert.deepEqual(items.find((item) => item.label.startsWith('Branch health'))?.command, { type: 'tool', tool: 'health' })
})

test('every command the extension registers is in package.json, and every contributed command is registered', () => {
  const source = ['src/host/commands/register-commands.ts', 'src/host/pr/pr-commands.ts'].map((file) => readFileSync(join(ROOT, file), 'utf8')).join('\n')
  const registered = new Set([...source.matchAll(/command\('(\w+)'/g)].map((match) => `gitAtlas.${match[1]}`))
  // The full screen toggle is registered through the status bar's own command id.
  const contributed = new Set(manifest.contributes.commands.map((entry) => entry.command).filter((id) => id !== 'gitAtlas.toggleFullScreen'))
  assert.deepEqual([...registered].sort(), [...contributed].sort())
})

test('every contributed command has a title in sentence case', () => {
  for (const { command, title } of manifest.contributes.commands) assert.match(title, /^[A-Z][A-Za-z.\s]+$/, command)
})
