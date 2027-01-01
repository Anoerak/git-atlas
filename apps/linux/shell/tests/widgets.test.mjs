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
const Contrast = load(join(shell, "plasma", "dev.gitatlas.widget", "contents", "code", "contrast.js"))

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

// The colours of Breeze, and two that are hard to read as they come: a pale light theme and a dim dark one.
const THEMES = {
  "Breeze Light": [0xeff0f1, 0x232629, 0x3daee9, 0xda4453, 0xf67400, 0x27ae60],
  "Breeze Dark": [0x202326, 0xfcfcfc, 0x3daee9, 0xda4453, 0xf67400, 0x27ae60],
  "the stand-ins": [0x222222, 0xeeeeee, 0x3daee9, 0xda4453, 0xf67400, 0x27ae60],
  "pale light": [0xffffff, 0x999999, 0xbbddff, 0xffaaaa, 0xffdd88, 0xaaeebb],
  "dim dark": [0x000000, 0x555555, 0x112244, 0x441111, 0x443300, 0x113311],
}

test("every tone of the Plasma widget reads on the ground it paints, in a light and in a dark theme", () => {
  for (const [name, values] of Object.entries(THEMES)) {
    const [ground, text, accent, alert, running, ok] = values.map(Contrast.hex)
    const tones = Contrast.tones({ ground, text, accent, alert, running, ok })
    const over = (colour, share, base = tones.ground) => Contrast.mix(base, colour, share)
    const surfaces = [tones.ground, over(tones.text, Contrast.WASH), over(tones.text, Contrast.LIFT)]
    const atLeast = (what, colour, least, grounds = surfaces) => {
      for (const surface of grounds) {
        const found = Contrast.contrast(colour, surface)
        assert.ok(found >= least, `${name}: ${what} is ${found.toFixed(2)} to 1, under ${least}`)
      }
    }
    for (const tone of ["text", "dim", "faint", "accent", "alert", "running", "ok"]) atLeast(tone, tones[tone], 4.5)
    atLeast("edge", tones.edge, 3)
    tones.lanes.forEach((lane, index) => atLeast(`lane ${index}`, lane, 3))
    for (const tone of ["accent", "alert", "running", "ok"]) {
      atLeast(`${tone} on its badge`, tones[tone], 4.5, [over(tones[tone], Contrast.BADGE)])
      atLeast(`text on a ${tone} chip`, tones.text, 4.5, [over(tones[tone], Contrast.CHIP)])
    }
  }
})

test("on a dark theme the muted tones of the Plasma widget stay muted, and dim stands between faint and the text", () => {
  const [ground, text, accent, alert, running, ok] = THEMES["Breeze Dark"].map(Contrast.hex)
  const tones = Contrast.tones({ ground, text, accent, alert, running, ok })
  assert.ok(tones.faint.r < tones.dim.r && tones.dim.r < tones.text.r, "faint, dim, text")
  assert.deepEqual(tones.ground, ground, "the theme's own ground")
  assert.deepEqual(tones.text, text, "a text that already reads is left alone")
})

test("no file of the Plasma widget takes a colour round the tones", () => {
  const ui = join(work, "plasma", "contents", "ui")
  for (const file of ["Chip.qml", "CompactRepresentation.qml", "FullRepresentation.qml", "OperationBlock.qml", "ActivityBlock.qml"]) {
    const source = readFileSync(join(ui, file), "utf8")
    assert.ok(!/Qt\.darker|disabledTextColor|Kirigami\.Theme\./.test(source), file)
  }
})

test("the plasmoid uses only what the model exports", () => {
  const ui = join(work, "plasma", "contents", "ui")
  const used = ["main.qml", "CompactRepresentation.qml", "FullRepresentation.qml"].flatMap((file) =>
    [...readFileSync(join(ui, file), "utf8").replace(/^import .*$/gm, "").matchAll(/\bModel\.(\w+)/g)].map((match) => match[1]))
  assert.ok(used.length > 10)
  for (const name of used) assert.ok(name in Model, `Model.${name} is not exported`)
})

test("the extension, run over stand-ins for GNOME Shell, shows the activity in the bar and opens the menu of a row on a right click", () => {
  const feedFile = join(work, "gnome-feed.json")
  const text = sampleFeed()
  writeFileSync(feedFile, text)
  const result = spawnSync("node", ["--disable-warning=ExperimentalWarning", "--import", join(here, "gnome_register.mjs"), join(here, "gnome_harness.mjs"), join(work, "gnome"), feedFile], { encoding: "utf8" })
  assert.equal(result.status, 0, result.stderr)
  const got = JSON.parse(result.stdout.split("\n").find((line) => line.startsWith("GNOME_RESULT ")).slice("GNOME_RESULT ".length))
  assert.deepEqual(got.fails, [])
  const feed = Model.parseFeed(text)
  const repo = feed.repos[0]
  const view = Model.barState(feed, true)
  assert.equal(view.mode, "pill")
  assert.equal(got.text.text, view.text)
  assert.equal(got.text.visible, true)
  assert.match(got.text.style, /max-width: 18em/)
  assert.match(got.text.style, /color: #f66/, "an alert is red")
  assert.equal(got.text.count, "", "the count waits while an activity is shown")
  const menus = {
    Changes: Model.fileMenu(Model.groupedFiles(repo)[0].rows[0], repo),
    Pulls: Model.pullMenu(feed.pulls[0]),
    Inbox: Model.threadMenu(feed.threads[0]),
    Graph: Model.commitMenu(repo.commits[0], repo),
  }
  const opens = ["Show in Git Atlas", "Show in Graph", "Open on GitHub"]
  for (const [tab, menu] of Object.entries(menus)) {
    assert.deepEqual(got.menus[tab], plain(menu.filter((item) => !item.separator).map((item) => item.label)), `${tab}: the entries of the model, in its order`)
    const copy = menu.find((item) => item.label?.startsWith("Copy"))
    const open = menu.find((item) => opens.includes(item.label))
    assert.deepEqual(got[`${tab} copy`], { argv: [plain(copy.argv)], closed: 0, entriesShown: false }, `${tab}: copying runs the command, hides the row's menu and keeps the bar's menu open`)
    assert.deepEqual(got[`${tab} open`], { argv: [plain(open.argv)], closed: 1, shownAgain: true }, `${tab}: a second right click shows the menu again, opening the app closes the bar's menu`)
  }
  assert.deepEqual(got.left, [plain(Model.noticeArgs("pull", feed.pulls[0].url))], "a left click still opens the pull request")
  // The card above the tabs, as the other two cards have it.
  const operation = Model.operationView(feed, repo)
  const lead = Model.leadView(feed.activities.filter((item) => item.kind !== "operation"))
  assert.ok(got.words.includes(operation.title), "the block of the stopped operation")
  assert.ok(got.words.includes(operation.detail), "what is needed to go on")
  assert.ok(got.words.includes(lead.title) && got.words.includes(lead.lines[0]), "the details of the lead activity: what it is, and the pull request it is about")
  assert.equal(got.words.filter((text) => text === "Rebase stopped").length, 0, "the operation has its block, not a pill as well")
  assert.deepEqual(got.continue, { reactive: operation.canContinue, focus: operation.canContinue }, "Continue waits for the conflicts to be solved")
  assert.deepEqual(got.abort, { argv: [plain(Model.abortArgs(repo.path))], closed: 1 }, "Abort asks the app, which asks the user, and closes the menu")
  assert.deepEqual(got.options, ["Settings", "Open Repository\u2026", "Open Git Atlas", "Quit Git Atlas"])
  assert.deepEqual(got.quit, [plain(Model.plainArgs("quit"))])
  assert.equal(got.amend.before, "Commit message")
  assert.equal(got.amend.after, "Keep the message, or write a new one")
  assert.ok(got.amend.commit, "the button says Amend while amending")
  assert.equal(got.notices, 0)
})

test("the extension reads the feed with the model's bounded command and not by loading the file", () => {
  const source = readFileSync(join(work, "gnome", "extension.js"), "utf8")
  assert.ok(source.includes("Model.feedReadCommand(") && source.includes("Model.readFeedText("))
  assert.ok(!/load_contents|parseFeed/.test(source), "the file is not loaded whole")
  const feedFile = join(work, "gnome-read-feed.json")
  writeFileSync(feedFile, sampleFeed())
  const result = spawnSync("node", ["--disable-warning=ExperimentalWarning", "--import", join(here, "gnome_register.mjs"), join(here, "gnome_read_harness.mjs"), join(work, "gnome"), feedFile], { encoding: "utf8" })
  assert.equal(result.status, 0, result.stderr)
  const got = JSON.parse(result.stdout.split("\n").find((line) => line.startsWith("GNOME_READ ")).slice("GNOME_READ ".length))
  assert.deepEqual(got.command, plain(Model.feedReadCommand("/state/git-atlas/feed.json")))
  assert.equal(got.shown, "pill")
  assert.equal(got.tooBig, "away", "a feed past the limit is not shown")
  assert.deepEqual(got.whileReading, { started: 1, held: 1 }, "changes during a read do not start more reads")
  assert.deepEqual(got.afterFirst, { started: 2, held: 1 }, "and one read follows it")
  assert.deepEqual(got.afterSecond, { started: 2, held: 0 })
  assert.deepEqual(got.afterDisable, { started: 1, held: 0 }, "a disable ends the reading")
  assert.deepEqual(got.cannotStart, { mode: "away", started: 0 })
  assert.deepEqual(got.afterRecovery, { mode: "pill", started: 1 }, "a read that could not start does not stop the next one")
})

test("the plasmoid reads the feed with the model's bounded line and not with cat", () => {
  const main = readFileSync(join(work, "plasma", "contents", "ui", "main.qml"), "utf8")
  assert.ok(main.includes("Model.feedReadLine(") && main.includes("Model.readFeedText("))
  assert.ok(!/\bcat\b/.test(main) && !/parseFeed\(data/.test(main), "the file is not printed whole, and what the engine prints is read through the limit")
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

// The catalogs of every language of po/LINGUAS, where each shell looks for them: Plasma in the widget's own locale folder, named for its
// domain, GNOME in the extension's, named for its gettext-domain. A compiled catalog starts with the gettext magic number.
const languages = readFileSync(join(shell, "..", "po", "LINGUAS"), "utf8").split("\n").filter((line) => !line.startsWith("#")).join(" ").split(/\s+/).filter(Boolean)
const omarchyCode = { pt_BR: "pt-BR", zh_CN: "zh-CN", nb: "no" }

test("both packages carry a compiled catalog for every language, under the domain each shell reads", () => {
  assert.equal(languages.length, 15)
  const magic = (path) => readFileSync(path).readUInt32LE(0)
  const gnome = JSON.parse(readFileSync(join(work, "gnome", "metadata.json"), "utf8"))
  assert.equal(gnome["gettext-domain"], "git-atlas@gitatlas.dev")
  for (const lang of languages) {
    assert.equal(magic(join(work, "plasma", "contents", "locale", lang, "LC_MESSAGES", "plasma_applet_dev.gitatlas.widget.mo")), 0x950412de, "plasma " + lang)
    assert.equal(magic(join(work, "gnome", "locale", lang, "LC_MESSAGES", gnome["gettext-domain"] + ".mo")), 0x950412de, "gnome " + lang)
  }
})

test("the Omarchy plugin carries a JSON catalog for every language, and English for the plural forms", () => {
  const folder = join(shell, "anoerak.git-atlas", "i18n")
  for (const lang of languages) {
    const catalog = JSON.parse(readFileSync(join(folder, (omarchyCode[lang] || lang) + ".json"), "utf8"))
    assert.ok(Object.keys(catalog).length >= 100, lang + " is nearly empty")
  }
  const english = JSON.parse(readFileSync(join(folder, "en.json"), "utf8"))
  assert.ok(Object.values(english).every((entry) => entry.one && entry.other), "en.json holds the plural entries only")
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
  const entryOf = (menu, label) => menu.find((item) => item.label === label).argv
  const line = (menu) => menu.map((item) => (item.separator ? "-" : item.label)).join("|")
  const fileMenu = Model.fileMenu(firstUnstaged, repo)
  const threadMenu = Model.threadMenu(feed.threads[0])
  const pullMenu = Model.pullMenu(feed.pulls.find((pull) => pull.number === 771))
  const commitMenu = Model.commitMenu(repo.commits.find((commit) => commit.hash === "70fce41aa01"), repo)
  const expected = [
    entryOf(fileMenu, "Copy Path"),
    Model.stageArgs(repo.path, firstUnstaged.path, true),
    Model.commitArgs(repo.path, message, false),
    entryOf(threadMenu, "Copy Link"),
    Model.threadArgs(feed.threads[0].id, true),
    Model.threadArgs(feed.threads[0].id, false),
    Model.noticeArgs("pull", feed.pulls.find((pull) => pull.number === 778).url),
    entryOf(pullMenu, "Copy Reference"),
    entryOf(pullMenu, "Show in Git Atlas"),
    Model.noticeArgs("graph", repo.path),
    Model.startArgs(),
    entryOf(commitMenu, "Copy Commit Hash"),
  ].map((argv) => Shell.line(argv))
  const sent = [...output.matchAll(/qml: RUN (.*) # \d+$/gm)].map((match) => match[1])
  assert.deepEqual(sent, expected)
  // A widget that previews nothing reads the feed itself, with the line of the model, on start.
  const reads = [...output.matchAll(/qml: RUN (.*) # feed\.json \d+$/gm)].map((match) => match[1])
  assert.deepEqual(reads, [Model.feedReadLine('"${XDG_STATE_HOME:-$HOME/.local/state}/git-atlas/feed.json"')])
  assert.match(output, /STATE mode=pill count=4/)
  const left = Model.barState(feed, true).text
  assert.ok(output.includes(`COMPACT count=4 away=false pill=true text=${left} wide=true`), "the panel shows the text of the first activity")
  // The menus are the model's own: the same entries in the same order, one line each.
  assert.ok(output.includes(`MENU file ${line(fileMenu)}`), output)
  assert.ok(output.includes(`MENU thread ${line(threadMenu)}`), output)
  assert.ok(output.includes(`MENU pull ${line(pullMenu)}`), output)
  assert.ok(output.includes(`MENU commit ${line(commitMenu)}`), output)
  assert.match(output, /EXPANDED menu=false/, "an entry that opens the app closes the popup")
  assert.match(output, /EXPANDED after=false/, "opening something in the app closes the popup")
  assert.match(output, /AWAY mode=away/)
  assert.match(output, /HIDDEN mode=hidden/)
})
