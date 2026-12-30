// A build with no change to the site must give the same feed.json, or the Pages workflow commits a new gh-pages revision on every push.
// Run with: node --test site/build.test.mjs
import { test } from "node:test"
import assert from "node:assert/strict"
import fs from "node:fs"
import os from "node:os"
import path from "node:path"
import { execFileSync } from "node:child_process"
import { fileURLToPath } from "node:url"

const here = path.dirname(fileURLToPath(import.meta.url))
const feedScript = path.join(here, "..", "apps", "linux", "shell", "anoerak.git-atlas", "tests", "offscreen", "sample_feed.py")
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
const feed = (env) => execFileSync("python3", ["-I", feedScript], { encoding: "utf8", env: { PATH: process.env.PATH, ...env } })

test("the sample feed takes its clock from ATLAS_SAMPLE_NOW and the real time without it", () => {
  const pinned = JSON.parse(feed({ ATLAS_SAMPLE_NOW: "1798027200" }))
  assert.equal(pinned.generatedAt, "2026-12-23T12:00:00Z")
  const before = Date.now()
  const free = Date.parse(JSON.parse(feed({})).generatedAt)
  assert.ok(Math.abs(free - before) < 30_000, "without the variable the feed is dated now")
})

test("two builds of the site, a second apart, give the same feed.json", async () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "atlas-site-"))
  try {
    const list = path.join(tmp, "releases.json")
    fs.writeFileSync(list, "[]")
    const build = (dir) => execFileSync("bash", [path.join(here, "build.sh"), dir], { env: { PATH: process.env.PATH, RELEASES_JSON: list }, stdio: "pipe" })
    build(path.join(tmp, "a"))
    await sleep(1200)
    build(path.join(tmp, "b"))
    const feedOf = (dir) => fs.readFileSync(path.join(tmp, dir, "feed.json"), "utf8")
    assert.equal(feedOf("a"), feedOf("b"))
    assert.equal(JSON.parse(feedOf("a")).generatedAt, "2026-12-23T12:00:00Z")
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true })
  }
})
