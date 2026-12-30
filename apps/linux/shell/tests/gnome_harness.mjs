// Runs the built GNOME extension over the stand-ins of gnome_loader.mjs: node gnome_harness.mjs EXTENSION_FOLDER FEED_FILE.
// It right clicks the rows the way a user would and prints what the extension asked the app for, one JSON object on the last line.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [folder, feedFile] = process.argv.slice(2)
globalThis.FEED_TEXT = readFileSync(feedFile, 'utf8')
const url = (name) => pathToFileURL(join(folder, name)).href
const { default: Extension } = await import(url('extension.js'))
const { ran } = await import('gi://Gio').then((module) => module)
const Main = await import('resource:///org/gnome/shell/ui/main.js')

const out = { fails: [] }
const fail = (what) => out.fails.push(what)
new Extension().enable()
const bar = globalThis.INDICATOR
if (!bar) throw new Error('the extension did not put its indicator on the panel')

const everything = (actor, found = []) => {
  found.push(actor)
  for (const child of actor.children ?? []) everything(child, found)
  return found
}
const labelOf = (button) => button.label ?? everything(button).map((actor) => actor.text).find((text) => typeof text === 'string' && text !== '') ?? ''
const buttons = () => everything(bar._body).filter((actor) => 'reactive' in actor && 'can_focus' in actor)
const rows = () => buttons().filter((button) => button.button_mask === 5)
const named = (label) => buttons().find((button) => button.label === label)
const click = (button, which = 1) => button.emit('clicked', which)
const shown = (button) => { for (let at = button; at; at = at.parent) if (at.visible === false) return false; return true }

// The top bar: the text of the activity, in its colour, and no count while it is there.
out.text = {text: bar._text.text, visible: bar._text.visible, style: bar._text.style, count: bar._count.text}

bar.menu.open()
const tabs = ['Changes', 'Pulls', 'Inbox', 'Graph']
const menus = {}
for (const tab of tabs) {
  if (tab !== 'Changes') click(buttons().find((button) => (button.label ?? '').startsWith(tab)))
  const row = rows()[0]
  if (!row) { fail(`no row on ${tab}`); continue }
  const before = ran.length
  click(row, 3)
  const entries = row.parent.parent.children[1]
  if (!entries) { fail(`a right click on a row of ${tab} opened no menu`); continue }
  menus[tab] = everything(entries).filter((actor) => 'label' in actor).map((actor) => actor.label)
  // The entry that copies leaves the menu of the bar open and hides the row's; the one that opens the app closes it.
  const copy = everything(entries).find((actor) => actor.label?.startsWith('Copy'))
  const open = everything(entries).find((actor) => actor.label === 'Show in Git Atlas' || actor.label === 'Show in Graph' || actor.label === 'Open on GitHub')
  const closedBefore = bar.closed
  click(copy)
  out[`${tab} copy`] = {argv: ran.slice(before), closed: bar.closed - closedBefore, entriesShown: shown(entries)}
  click(row, 3)
  const again = shown(entries)
  const mid = ran.length
  click(open)
  out[`${tab} open`] = {argv: ran.slice(mid), closed: bar.closed - closedBefore, shownAgain: again}
  bar.menu.open()
}
// A left click still does what it did, and a right click on a row with no menu does nothing.
click(buttons().find((button) => (button.label ?? '').startsWith('Pulls')))
const left = ran.length
click(rows()[0], 1)
out.left = ran.slice(left)
out.menus = menus

// The card above the tabs: the block of the stopped operation, the details of the checks, and no pill for the operation the block says.
bar.menu.open()
click(buttons().find((button) => (button.label ?? '').startsWith('Changes')))
const words = () => everything(bar._body).flatMap((actor) => [actor.text, actor.label]).filter((text) => typeof text === 'string' && text !== '')
out.words = words()
const continues = named('Continue')
out.continue = { reactive: continues?.reactive, focus: continues?.can_focus }
const before = ran.length
const closedBefore = bar.closed
click(buttons().find((button) => (button.label ?? '').startsWith('Abort ')))
out.abort = { argv: ran.slice(before), closed: bar.closed - closedBefore }
// The options: a chip opens the four entries, and Quit asks the app to quit and closes the menu.
bar.menu.open()
click(named('\u22ef'))
out.options = words().filter((text) => ['Settings', 'Open Repository\u2026', 'Open Git Atlas', 'Quit Git Atlas'].includes(text))
const quit = ran.length
click(named('Quit Git Atlas'))
out.quit = ran.slice(quit)
// Amending: the chip turns it on, the hint and the button change with it.
bar.menu.open()
const hint = () => everything(bar._body).find((actor) => 'hint_text' in actor)?.hint_text
out.amend = { before: hint() }
click(buttons().find((button) => (button.label ?? '').startsWith('Amend ')))
out.amend.after = hint()
out.amend.commit = words().includes('Amend')
out.notices = Main.notices.length
console.log('GNOME_RESULT ' + JSON.stringify(out))
