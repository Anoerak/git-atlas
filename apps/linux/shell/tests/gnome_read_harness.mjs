// How the built GNOME extension reads the feed, over the stand-ins of gnome_loader.mjs: node gnome_read_harness.mjs EXTENSION_FOLDER FEED_FILE.
// The stand-in process answers a read with the text of the feed (or holds it back), so what this checks is the extension's own part: which
// command it runs, what it makes of the answer, and that a change during a read, a read that cannot start and a disable are handled.
// What a real process, a real monitor and GNOME Shell do is not tested here. One JSON object on the last line.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [folder, feedFile] = process.argv.slice(2)
const sample = readFileSync(feedFile, 'utf8')
const url = (name) => pathToFileURL(join(folder, name)).href
const { default: Extension } = await import(url('extension.js'))
const Model = await import(url('model.js'))
const { ran, reads, monitor } = await import('gi://Gio').then((module) => module)

const out = {}
const start = (text) => {
  ran.length = 0
  reads.started = 0
  reads.fail = false
  reads.held.length = 0
  monitor.handlers.length = 0
  globalThis.FEED_TEXT = text
  globalThis.INDICATOR = null
  const extension = new Extension()
  extension.enable()
  return extension
}
const change = () => { for (const handler of monitor.handlers) handler() }
const mode = () => globalThis.INDICATOR._view?.mode

// A feed is read by the model's command on the path of the state folder, and shown.
let extension = start(sample)
out.command = ran[0]
out.expected = Model.feedReadCommand('/state/git-atlas/feed.json')
out.shown = mode()
extension.disable()

// A feed past the limit is not shown, though it is a feed followed by nothing but blanks.
extension = start(sample + ' '.repeat(Model.FEED_MAX_BYTES))
out.tooBig = mode()
extension.disable()

// Three changes while a read runs make one more read after it, not three, and nothing is left running at the end.
globalThis.HOLD_READS = true
extension = start(sample)
change(); change(); change()
out.whileReading = { started: reads.started, held: reads.held.length }
reads.release()
out.afterFirst = { started: reads.started, held: reads.held.length }
reads.release()
out.afterSecond = { started: reads.started, held: reads.held.length }
extension.disable()

// A disable while a read runs: the answer comes to nothing and starts no read.
extension = start(sample)
change()
extension.disable()
reads.release()
out.afterDisable = { started: reads.started, held: reads.held.length }
globalThis.HOLD_READS = false

// A read that cannot start leaves the bar without a feed, and the next change reads again.
reads.fail = true
globalThis.FEED_TEXT = sample
ran.length = 0
reads.started = 0
monitor.handlers.length = 0
globalThis.INDICATOR = null
extension = new Extension()
extension.enable()
out.cannotStart = { mode: mode(), started: reads.started }
reads.fail = false
change()
out.afterRecovery = { mode: mode(), started: reads.started }
extension.disable()

console.log('GNOME_READ ' + JSON.stringify(out))
