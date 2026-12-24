// Checks of the Plasma widget and the GNOME extension that need no desktop: `node --test shell/tests` from apps/linux.
// What they cannot check is Plasma or GNOME Shell themselves (see README.md): the QML runs over stand-ins for the Plasma modules, and the
// extension is only read, not run.
import { test } from "node:test"
import assert from "node:assert/strict"
import { execFileSync, spawnSync } from "node:child_process"
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import vm from "node:vm"
import { fileURLToPath, pathToFileURL } from "node:url"
import { dirname, join } from "node:path"

const here = dirname(fileURLToPath(import.meta.url))
const shell = join(here, "..")
const work = mkdtempSync(join(tmpdir(), "git-atlas-widgets-"))
process.on("exit", () => rmSync(work, { recursive: true, force: true }))

const plain = (value) => JSON.parse(JSON.stringify(value))
function load(path) {
  const context = { module: { exports: {} } }
  vm.runInNewContext(readFileSync(path, "utf8").replace(/^\.pragma library\n/, ""), context)
  return context.module.exports
}
const Model = load(join(shell, "anoerak.git-atlas", "Model.js"))
const Shell = load(join(shell, "plasma", "dev.gitatlas.widget", "contents", "code", "shell_line.js"))

execFileSync("bash", [join(shell, "build.sh"), "plasma", join(work, "plasma")])
execFileSync("bash", [join(shell, "build.sh"), "gnome", join(work, "gnome")])

const sampleFeed = () => execFileSync("python3", ["-I", join(shell, "anoerak.git-atlas", "tests", "offscreen", "sample_feed.py")], { encoding: "utf8" })

test("a command becomes one shell line that gives back exactly its words, and nothing in a word is run", () => {
  // If the quoting were wrong, the words that hold a command would run it. The only command they hold makes a file in the test's own
  // folder, so a failure shows as a file that should not be there and harms nothing.
  const marks = ["by-substitution", "by-backticks", "by-semicolon", "by-pipe"].map((name) => join(work, name))
  const words = [
    "plain", "it's", 'say "hi"', "line\nbreak", `$(touch ${marks[0]})`, `\`touch ${marks[1]}\``, `'; touch ${marks[2]} #`, `x | touch ${marks[3]}`,
    "a;b&c", "*", "~", "-n", "", "é日本 \u{1f600}", "back\\slash", "%s %d", "#hash", "$HOME ${HOME}",
  ]
  const line = Shell.line(["printf", "%s\\0", ...words])
  const out = execFileSync("sh", ["-c", line + " # 7"], { encoding: "utf8", cwd: work })
  assert.deepEqual(out.split("\0").slice(0, -1), words)
  for (const mark of marks) assert.ok(!existsSync(mark), `${mark} was made: a word was run as a command`)
})

test("the extension's model is a module that loads in strict mode and says the same as the plugin's", async () => {
  const module = await import(pathToFileURL(join(work, "gnome", "model.js")).href)
  assert.deepEqual(Object.keys(module).sort(), Object.keys(Model).sort(), "the same names are exported")
  const text = sampleFeed()
  const feed = module.parseFeed(text)
  const same = Model.parseFeed(text)
  assert.deepEqual(plain(feed), plain(same))
  assert.deepEqual(plain(module.barState(feed, true)), plain(Model.barState(same, true)))
  assert.deepEqual(plain(module.commitArgs("/r", 'a "b"\nc', true)), plain(Model.commitArgs("/r", 'a "b"\nc', true)))
  const now = Date.now()
  assert.equal(module.statusLine("Changes", feed, feed.repos[0], now), Model.statusLine("Changes", same, same.repos[0], now))
})

test("the extension is valid module code and uses only what the model exports", async () => {
  const source = readFileSync(join(work, "gnome", "extension.js"), "utf8")
  const check = spawnSync("node", ["--input-type=module", "--check"], { input: source, encoding: "utf8" })
  assert.equal(check.status, 0, check.stderr)
  const exported = new Set(Object.keys(await import(pathToFileURL(join(work, "gnome", "model.js")).href)))
  const used = [...source.matchAll(/\bModel\.(\w+)/g)].map((match) => match[1])
  assert.ok(used.length > 10)
  for (const name of used) assert.ok(exported.has(name), `Model.${name} is not exported`)
})

test("the plasmoid uses only what the model exports", () => {
  const ui = join(work, "plasma", "contents", "ui")
  const used = ["main.qml", "CompactRepresentation.qml", "FullRepresentation.qml"].flatMap((file) =>
    [...readFileSync(join(ui, file), "utf8").replace(/^import .*$/gm, "").matchAll(/\bModel\.(\w+)/g)].map((match) => match[1]))
  assert.ok(used.length > 10)
  for (const name of used) assert.ok(name in Model, `Model.${name} is not exported`)
})

test("both packages say what they are", () => {
  const plasma = JSON.parse(readFileSync(join(work, "plasma", "metadata.json"), "utf8"))
  assert.equal(plasma.KPlugin.Id, "dev.gitatlas.widget")
  assert.equal(plasma.KPackageStructure, "Plasma/Applet")
  assert.equal(plasma["X-Plasma-API-Minimum-Version"], "6.0")
  const gnome = JSON.parse(readFileSync(join(work, "gnome", "metadata.json"), "utf8"))
  assert.equal(gnome.uuid, "git-atlas@gitatlas.dev")
  assert.ok(gnome["shell-version"].length >= 3 && gnome["shell-version"].every((version) => /^\d+$/.test(version)))
})

const hasQml = spawnSync("qml6", ["--version"]).status === 0
test("the plasmoid, over stand-ins for Plasma, draws its tabs and sends the commands the app is expected to get", { skip: !hasQml && "qml6 is not installed" }, () => {
  const feedFile = join(work, "feed.json")
  const text = sampleFeed()
  writeFileSync(feedFile, text)
  const result = spawnSync("bash", [join(here, "plasma.sh"), join(work, "plasma"), feedFile], { encoding: "utf8" })
  const output = result.stdout + result.stderr
  assert.ok(output.includes("PLASMA_DONE"), output)
  assert.ok(!/FAIL|TypeError|ReferenceError|Error:|is not defined|unavailable/.test(output), output)
  const feed = Model.parseFeed(text)
  const repo = feed.repos[0]
  const firstUnstaged = Model.groupedFiles(repo).flatMap((group) => group.rows).find((file) => file.group !== "staged")
  const message = 'Fix: it\'s "quoted"\nsecond line $(not run)'
  const expected = [
    Model.stageArgs(repo.path, firstUnstaged.path, true),
    Model.commitArgs(repo.path, message, false),
    Model.threadArgs(feed.threads[0].id, true),
    Model.threadArgs(feed.threads[0].id, false),
    Model.noticeArgs("pull", feed.pulls.find((pull) => pull.number === 778).url),
    Model.noticeArgs("graph", repo.path),
    Model.startArgs(),
  ].map((argv) => Shell.line(argv))
  const sent = [...output.matchAll(/qml: RUN (.*) # \d+$/gm)].map((match) => match[1])
  assert.deepEqual(sent, expected)
  assert.match(output, /STATE mode=pill count=4/)
  assert.match(output, /COMPACT count=4 away=false/)
  assert.match(output, /EXPANDED after=false/, "opening something in the app closes the popup")
  assert.match(output, /AWAY mode=away/)
  assert.match(output, /HIDDEN mode=hidden/)
})
