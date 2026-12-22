import assert from 'node:assert/strict'
import { test } from 'node:test'
import { FullScreen } from '../../src/host/ui/full-screen.ts'
import { EventEmitter, recorded } from './vscode-stub.ts'

function fakeEditor() {
  const closed = new EventEmitter<void>()
  const calls: string[] = []
  const editor = {
    open: () => void calls.push('open'),
    whenActive: () => Promise.resolve().then(() => void calls.push('active')),
    onDidClose: closed.event as never,
  }
  return { editor, calls, close: () => closed.fire(undefined) }
}

const sideBarCommands = () => recorded.commands.filter((name) => name.startsWith('workbench.action.'))

test('full screen: entering opens the tab, hides the side bars and reports the change', async () => {
  recorded.commands.length = 0
  const { editor, calls } = fakeEditor()
  const fullScreen = new FullScreen(editor, () => 1)
  const changes: boolean[] = []
  fullScreen.onDidChange((value) => void changes.push(value))
  await fullScreen.toggle()
  assert.equal(fullScreen.active, true)
  assert.deepEqual(calls, ['open', 'active'])
  assert.deepEqual(sideBarCommands(), ['workbench.action.maximizeEditorHideSidebar'])
  assert.deepEqual(changes, [true])
})

test('full screen: leaving shows both side bars again and returns to the editor', async () => {
  recorded.commands.length = 0
  const { editor } = fakeEditor()
  const fullScreen = new FullScreen(editor, () => 1)
  await fullScreen.toggle()
  recorded.commands.length = 0
  await fullScreen.toggle()
  assert.equal(fullScreen.active, false)
  assert.deepEqual(sideBarCommands(), ['workbench.action.focusSideBar', 'workbench.action.focusAuxiliaryBar', 'workbench.action.focusActiveEditorGroup'])
})

test('full screen: with several editor groups, leaving also restores the group size', async () => {
  const { editor } = fakeEditor()
  const fullScreen = new FullScreen(editor, () => 2)
  await fullScreen.toggle()
  recorded.commands.length = 0
  await fullScreen.toggle()
  assert.equal(sideBarCommands()[0], 'workbench.action.toggleMaximizeEditorGroup')
})

test('full screen: closing the tab leaves full screen, and closing it again does nothing', async () => {
  const { editor, close } = fakeEditor()
  const fullScreen = new FullScreen(editor, () => 1)
  await fullScreen.toggle()
  recorded.commands.length = 0
  close()
  await new Promise((resolve) => setTimeout(resolve, 20))
  assert.equal(fullScreen.active, false)
  assert.equal(sideBarCommands().length, 3)
  close()
  await new Promise((resolve) => setTimeout(resolve, 20))
  assert.equal(sideBarCommands().length, 3)
})
