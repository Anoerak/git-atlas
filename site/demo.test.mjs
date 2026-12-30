// The demo page takes its texts and its logic from Model.js, the file the Linux widgets share. These tests fail when a change there would
// leave the page calling something that is gone, so that the page is not the last to know. Run them with: node --test site/
import { test } from "node:test"
import assert from "node:assert/strict"
import fs from "node:fs"
import path from "node:path"
import { execFileSync } from "node:child_process"
import { fileURLToPath } from "node:url"

const here = path.dirname(fileURLToPath(import.meta.url))
const shell = path.join(here, "..", "apps", "linux", "shell", "anoerak.git-atlas")
const demo = fs.readFileSync(path.join(here, "demo.js"), "utf8")
// What the page calls, not what its comments say.
const code = demo.replace(/^\s*\/\/.*$/gm, "")

// A file of the widgets is plain JavaScript with the line of QML that says it is a library on top.
const load = (file, wanted) => new Function("module", `${fs.readFileSync(path.join(shell, file), "utf8").replace(/^\.pragma library\n/, "")}\n;return ${wanted}`)({ exports: {} })
const Model = load("Model.js", "exported")
const Icons = load("Icons.js", "module.exports")
const feed = Model.parseFeed(execFileSync("python3", ["-I", path.join(shell, "tests", "offscreen", "sample_feed.py")], { encoding: "utf8" }))
const now = Date.parse(feed.generatedAt)

// Written in the page as a check on what exists: it asks for the function when there is one.
const OPTIONAL = new Set(["commitTips"])

test("every Model function the page calls exists", () => {
  const used = new Set([...code.matchAll(/\bModel\.([A-Za-z_]+)/g)].map((m) => m[1]))
  assert.ok(used.size > 10, "the page uses the model")
  const missing = [...used].filter((name) => !(name in Model) && !OPTIONAL.has(name))
  assert.deepEqual(missing, [])
})

test("every icon the page names exists", () => {
  const named = new Set([...demo.matchAll(/svg\(Icons, "([a-z]+)"/g)].map((m) => m[1]))
  for (const m of demo.matchAll(/icon: "([a-z]+)"/g)) named.add(m[1])
  for (const item of feed.activities) named.add(item.icon)
  for (const state of ["success", "failure", "pending"]) named.add(Model.checksIcon(state))
  const missing = [...named].filter((name) => !(name in Icons.PATHS))
  assert.deepEqual(missing, [])
})

test("the views have the fields the page reads", () => {
  const repo = Model.pickRepo(feed, "")
  const operation = Model.operationView(feed, repo)
  for (const key of ["kind", "title", "segments", "fraction", "stuck", "stoppedHash", "stoppedSubject", "detail", "files", "more", "canContinue", "total"]) assert.ok(key in operation, `operation.${key}`)
  const pills = feed.activities.filter((item) => item.kind !== "operation")
  const lead = Model.leadView(pills)
  for (const key of ["icon", "tint", "title", "lines", "bar", "words"]) assert.ok(key in lead, `lead.${key}`)
  for (const part of lead.bar) assert.ok("tint" in part && "n" in part)
  for (const key of ["checks", "number", "title", "meta"]) assert.ok(key in Model.pullTips(feed.pulls[0], now), `pullTips.${key}`)
  for (const key of ["dot", "title", "meta"]) assert.ok(key in Model.threadTips(feed.threads[0], now), `threadTips.${key}`)
  assert.ok("text" in Model.activityTips(feed.activities[0]))
  for (const group of Model.groupedFiles(repo)) for (const key of ["key", "label", "rows"]) assert.ok(key in group, `group.${key}`)
  for (const commit of repo.commits) for (const key of ["hash", "subject", "author", "time", "refs", "column", "color", "merge", "lanes"]) assert.ok(key in commit, `commit.${key}`)
})

test("the segments of a stopped operation are the ones the stylesheet draws", () => {
  const css = fs.readFileSync(path.join(here, "style.css"), "utf8")
  const operation = Model.operationView(feed, Model.pickRepo(feed, ""))
  for (const segment of new Set(operation.segments)) assert.ok(css.includes(`.steps i.${segment}`) || segment === "todo", `.steps i.${segment}`)
})

test("the keys the footer promises are handled", () => {
  const keys = [...demo.matchAll(/Graph: "([^"]+)"|Changes: "([^"]+)"|Pulls: "([^"]+)"|Inbox: "([^"]+)"/g)].map((m) => m.slice(1).find(Boolean)).join(" ")
  assert.match(keys, /Space/)
  // A key named in a footer, and the check in the key handler that answers it.
  const handled = { "Space": /event\.key === " "/, "a all": /event\.key === "a"/, "c commit": /event\.key === "c"/, "d done": /event\.key === "d"/, "m mute": /event\.key === "m"/, "r repository": /event\.key === "r"/ }
  for (const [promise, check] of Object.entries(handled)) if (keys.includes(promise)) assert.match(demo, check, promise)
})
