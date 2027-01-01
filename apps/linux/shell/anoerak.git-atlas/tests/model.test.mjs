// Runs the logic of the widget under node: `node --test shell/anoerak.git-atlas/tests` from apps/linux.
import { test } from "node:test"
import assert from "node:assert/strict"
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs"
import { execFileSync, spawnSync } from "node:child_process"
import { tmpdir } from "node:os"
import vm from "node:vm"
import { fileURLToPath } from "node:url"
import { dirname, join } from "node:path"

const here = dirname(fileURLToPath(import.meta.url))
const context = { module: { exports: {} } }
vm.runInNewContext(readFileSync(join(here, "..", "Model.js"), "utf8").replace(/^\.pragma library\n/, ""), context)
const M = context.module.exports
// The logic runs in a context of its own, so its arrays and objects have other prototypes: compare what they hold.
const plain = (value) => JSON.parse(JSON.stringify(value))
const same = (actual, expected) => assert.deepStrictEqual(plain(actual), plain(expected))

const feedText = (extra = {}) => JSON.stringify({
  version: 1, running: true, signedIn: true, login: "mira", generatedAt: "2026-12-16T00:00:00Z",
  needs: { total: 4, reviews: 2, failing: 1, changesRequested: 0 }, inbox: { unread: 3, reviewRequested: 1, ciFailures: 0 },
  pulls: [], threads: [], activities: [], repos: [], ...extra,
})
const NOW = Date.parse("2026-12-16T00:00:30Z")

test("a feed of another version or a text that is not JSON is not read", () => {
  assert.equal(M.parseFeed("not json"), null)
  assert.equal(M.parseFeed(""), null)
  assert.equal(M.parseFeed(JSON.stringify({ version: 2 })), null)
  assert.equal(M.parseFeed("[]"), null)
  assert.notEqual(M.parseFeed(feedText()), null)
})

const readFeedFile = (path, env = process.env) => {
  const [program, ...args] = M.feedReadCommand(path)
  return spawnSync(program, args, { maxBuffer: 64 * 1024 * 1024, timeout: 10000, env })
}

test("the feed is read when it is a regular file, a link to one included, and the path is only an argument", () => {
  const dir = mkdtempSync(join(tmpdir(), "feed-read-"))
  try {
    const feed = join(dir, "feed.json")
    writeFileSync(feed, feedText())
    assert.equal(readFeedFile(feed).stdout.toString(), feedText())
    symlinkSync(feed, join(dir, "link.json"))
    assert.equal(readFeedFile(join(dir, "link.json")).stdout.toString(), feedText())
    const odd = join(dir, "-a b'c\"$(touch marker).json")
    writeFileSync(odd, "x")
    assert.equal(readFeedFile(odd).stdout.toString(), "x")
    assert.throws(() => readFileSync(join(dir, "marker")), { code: "ENOENT" })
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test("a file past the limit is read one byte past it and no more, whatever its size", () => {
  const dir = mkdtempSync(join(tmpdir(), "feed-read-"))
  try {
    const big = join(dir, "big.json")
    writeFileSync(big, Buffer.alloc(M.FEED_MAX_BYTES + 100000, 32))
    const result = readFeedFile(big)
    assert.equal(result.status, 0)
    assert.equal(result.stdout.length, M.FEED_MAX_BYTES + 1)
    const exact = join(dir, "exact.json")
    writeFileSync(exact, Buffer.alloc(M.FEED_MAX_BYTES, 32))
    assert.equal(readFeedFile(exact).stdout.length, M.FEED_MAX_BYTES)
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test("what is not a regular file is not opened: an endless device, a pipe nobody writes to, a folder, nothing", () => {
  const dir = mkdtempSync(join(tmpdir(), "feed-read-"))
  try {
    const fifo = join(dir, "fifo")
    assert.equal(spawnSync("mkfifo", [fifo]).status, 0)
    mkdirSync(join(dir, "folder"))
    for (const path of ["/dev/zero", fifo, join(dir, "folder"), join(dir, "absent.json")]) {
      const started = Date.now()
      const result = readFeedFile(path)
      assert.equal(result.status, 3, path)
      assert.equal(result.stdout.length, 0, path)
      assert.ok(Date.now() - started < 2000, path + " took too long")
    }
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test("a read that stalls is ended after two seconds", () => {
  const dir = mkdtempSync(join(tmpdir(), "feed-read-"))
  try {
    const feed = join(dir, "feed.json")
    writeFileSync(feed, feedText())
    mkdirSync(join(dir, "bin"))
    writeFileSync(join(dir, "bin", "head"), "#!/bin/sh\nexec sleep 30\n", { mode: 0o755 })
    const started = Date.now()
    const result = readFeedFile(feed, { ...process.env, PATH: join(dir, "bin") + ":" + process.env.PATH })
    assert.equal(result.status, 124)
    assert.ok(Date.now() - started < 6000)
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test("a read that came back too big, or without a size, is not a feed", () => {
  const text = feedText()
  assert.notEqual(M.readFeed(Buffer.byteLength(text), text), null)
  assert.notEqual(M.readFeed(M.FEED_MAX_BYTES, text), null)
  assert.equal(M.readFeed(M.FEED_MAX_BYTES + 1, text), null)
  assert.equal(M.readFeed(undefined, text), null)
  assert.equal(M.readFeed(0, ""), null)
  assert.equal(M.readFeed(5, "nope!"), null)
})

// The Plasma widget runs this line through the shell of its executable engine, with the path expanded by that shell.
const PLASMA_WORD = '"${XDG_STATE_HOME:-$HOME/.local/state}/git-atlas/feed.json"'
const readFeedLine = (env, tail = " # feed.json 1") =>
  spawnSync("sh", ["-c", M.feedReadLine(PLASMA_WORD) + tail], { maxBuffer: 64 * 1024 * 1024, timeout: 10000, env: { PATH: process.env.PATH, ...env } })

test("the one line form reads the same way: the state folder or the home, a regular file only, past the limit by one byte", () => {
  const dir = mkdtempSync(join(tmpdir(), "feed-line-"))
  try {
    mkdirSync(join(dir, "state", "git-atlas"), { recursive: true })
    mkdirSync(join(dir, "home", ".local", "state", "git-atlas"), { recursive: true })
    const state = join(dir, "state", "git-atlas", "feed.json")
    const home = join(dir, "home", ".local", "state", "git-atlas", "feed.json")
    writeFileSync(state, "from the state folder")
    writeFileSync(home, "from the home")
    assert.equal(readFeedLine({ XDG_STATE_HOME: join(dir, "state"), HOME: join(dir, "home") }).stdout.toString(), "from the state folder")
    assert.equal(readFeedLine({ HOME: join(dir, "home") }).stdout.toString(), "from the home")
    assert.equal(readFeedLine({ XDG_STATE_HOME: "", HOME: join(dir, "home") }).stdout.toString(), "from the home")
    writeFileSync(state, Buffer.alloc(M.FEED_MAX_BYTES + 100000, 32))
    assert.equal(readFeedLine({ XDG_STATE_HOME: join(dir, "state"), HOME: dir }).stdout.length, M.FEED_MAX_BYTES + 1)
    // A state folder with a space in it is one word, and the comment the engine needs to tell two equal lines apart is only a comment.
    mkdirSync(join(dir, "a b", "git-atlas"), { recursive: true })
    writeFileSync(join(dir, "a b", "git-atlas", "feed.json"), "spaced")
    assert.equal(readFeedLine({ XDG_STATE_HOME: join(dir, "a b"), HOME: dir }, " # feed.json 7").stdout.toString(), "spaced")
    // What is not a regular file prints nothing and says so, and does not hold the line up.
    const started = Date.now()
    for (const make of [
      () => { rmSync(state); execFileSync("mkfifo", [state]) },
      () => { rmSync(state); symlinkSync("/dev/zero", state) },
      () => { rmSync(state); mkdirSync(state) },
      () => { rmSync(state, { recursive: true }) },
    ]) {
      make()
      const result = readFeedLine({ XDG_STATE_HOME: join(dir, "state"), HOME: dir })
      assert.equal(result.status, 3)
      assert.equal(result.stdout.length, 0)
    }
    assert.ok(Date.now() - started < 6000)
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test("the script of the line and of the command is one, with no single quote that would end the quoting of the line", () => {
  const command = M.feedReadCommand("/x")
  assert.ok(command[2].endsWith(M.feedReadLine('"$p"').replace(/^p="\$p"; /, "")))
  assert.ok(!command[2].includes("'"))
})

test("the length of a string in UTF-8 is what an encoder gives, and a string past the limit is not a feed", () => {
  const encoder = new TextEncoder()
  for (const text of ["", "abc", "é", "€", "𝄞", "a𝄞b€é", "\ud834", "\udd1e\ud834", "x\ud834y", "日本語のテキスト"]) {
    assert.equal(M.utf8Length(text), encoder.encode(text).length, JSON.stringify(text))
  }
  const text = feedText()
  assert.notEqual(M.readFeedText(text), null)
  assert.equal(M.readFeedText(text + " ".repeat(M.FEED_MAX_BYTES)), null)
  assert.equal(M.readFeedText("é".repeat(M.FEED_MAX_BYTES / 2 + 1)), null)
  assert.equal(M.readFeedText(undefined), null)
  assert.equal(M.readFeedText(""), null)
})

test("every value is checked, cut to a length and given a default", () => {
  const feed = M.parseFeed(feedText({
    needs: { total: -3, reviews: "many", failing: 1.9 },
    pulls: [{ number: "7", title: "x".repeat(900), section: "bogus" }, null, "text"],
    activities: [{ id: 5, kind: "checks", tint: "purple", title: "T", body: "no" }],
    repos: [{ name: "r", path: "/r", files: [{ path: "a", group: "bogus", status: "MM" }], commits: [{ hash: "h", refs: ["a", "b", "c", "d", "e"] }], conflicts: "no" }],
  }))
  same(feed.needs, { total: 0, reviews: 0, failing: 1, changesRequested: 0 })
  assert.equal(feed.pulls.length, 1)
  assert.equal(feed.pulls[0].number, 0)
  assert.equal(feed.pulls[0].title.length, 200)
  assert.equal(feed.pulls[0].section, "mine")
  assert.equal(feed.activities[0].tint, "info")
  assert.equal(feed.activities[0].id, "")
  same(feed.activities[0].body, {})
  assert.equal(feed.repos[0].files[0].group, "changed")
  assert.equal(feed.repos[0].files[0].status, "M")
  assert.equal(feed.repos[0].commits[0].refs.length, 4)
  same(feed.repos[0].conflicts, [])
})

test("the lists are capped whatever the file holds", () => {
  const many = (n, make) => Array.from({ length: n }, (_, i) => make(i))
  const feed = M.parseFeed(feedText({
    pulls: many(50, (i) => ({ number: i })), threads: many(50, (i) => ({ id: String(i) })), activities: many(50, (i) => ({ id: String(i) })),
    repos: many(50, (i) => ({ name: String(i), files: many(500, (n) => ({ path: String(n) })), commits: many(500, (n) => ({ hash: String(n) })) })),
  }))
  same([feed.pulls.length, feed.threads.length, feed.activities.length, feed.repos.length], [8, 6, 8, 8])
  same([feed.repos[0].files.length, feed.repos[0].commits.length], [40, 30])
})

test("the app counts as there only while it says so and has written lately", () => {
  const feed = M.parseFeed(feedText())
  assert.equal(M.isLive(feed, NOW), true)
  assert.equal(M.isLive(feed, NOW + 200000), false, "a crash leaves running true and the time stops")
  assert.equal(M.isLive(M.parseFeed(feedText({ running: false })), NOW), false)
  assert.equal(M.isLive(null, NOW), false)
})

test("the bar is away, at rest with a count, or a pill with the two most urgent activities", () => {
  const feed = M.parseFeed(feedText())
  assert.equal(M.barState(feed, false).mode, "away")
  assert.equal(M.barState(null, true).mode, "away")
  const rest = M.barState(feed, true)
  same([rest.mode, rest.count, rest.alert], ["rest", 4, false])
  const busy = M.parseFeed(feedText({ activities: [
    { id: "o", kind: "operation", title: "Rebase stopped", subtitle: "retry-budget onto main", tint: "alert", count: "1" },
    { id: "c", kind: "checks", title: "Checks running", subtitle: "#421", tint: "running", count: "3/5" },
  ] }))
  const pill = M.barState(busy, true)
  assert.equal(pill.mode, "pill")
  assert.equal(pill.text, "Rebase stopped · retry-budget onto main")
  same([pill.left.count, pill.right.count, pill.alert], ["1", "3/5", true])
})

test("the tooltip says what needs the user, in the words of the apps", () => {
  const feed = M.parseFeed(feedText())
  assert.equal(M.tooltip(feed, M.barState(feed, false)), "Git Atlas is not running")
  assert.equal(M.tooltip(feed, M.barState(feed, true)), "4 things need you: 2 reviews asked, 1 pull request failing, 3 unread")
  const none = M.parseFeed(feedText({ needs: { total: 0 }, inbox: {} }))
  assert.equal(M.tooltip(none, M.barState(none, true)), "Nothing needs you")
  const one = M.parseFeed(feedText({ needs: { total: 1, reviews: 1 }, inbox: {} }))
  assert.equal(M.tooltip(one, M.barState(one, true)), "1 thing needs you: 1 review asked")
})

test("the commit button says why it is off", () => {
  const repo = { staged: 0 }
  assert.equal(M.commitReason(null, "m", false), "No repository is open.")
  assert.equal(M.commitReason(repo, "  ", false), "Enter a commit message.")
  assert.equal(M.commitReason(repo, "m", false), "Nothing is staged. Stage some changes first.")
  assert.equal(M.commitReason({ staged: 1 }, "m", false), "")
  assert.equal(M.commitReason(repo, "", true), "", "an amend keeps the old message and needs nothing staged")
  assert.equal(M.commitReason({ staged: 1 }, "x".repeat(20001), false), "The message is too long.")
})

test("a repository is picked by path, then by a stopped operation, then the first", () => {
  const feed = M.parseFeed(feedText({ repos: [{ name: "a", path: "/a" }, { name: "b", path: "/b", operation: "merge" }, { name: "c", path: "/c" }] }))
  assert.equal(M.pickRepo(feed, "/c").name, "c")
  assert.equal(M.pickRepo(feed, "/nowhere").name, "b")
  assert.equal(M.pickRepo(M.parseFeed(feedText({ repos: [{ name: "a", path: "/a" }] })), "").name, "a")
  assert.equal(M.pickRepo(M.parseFeed(feedText()), ""), null)
})

test("the files are grouped as the Changes list has them and an empty group is left out", () => {
  const repo = M.parseFeed(feedText({ repos: [{ name: "r", path: "/r", files: [
    { path: "u", group: "untracked", status: "?" }, { path: "s", group: "staged", status: "M" }, { path: "x", group: "conflicted", status: "U" },
  ] }] })).repos[0]
  same(M.groupedFiles(repo).map((g) => g.key), ["conflicted", "staged", "untracked"])
  same(M.groupedFiles(null), [])
})

test("a string becomes GVariant text that keeps quotes, newlines, percent signs and what a shell would use", () => {
  assert.equal(M.gv("a"), '"a"')
  assert.equal(M.gv('say "hi"\nnext'), '"say \\"hi\\"\\nnext"')
  assert.equal(M.gv("100%s %d $HOME `date` \\n"), '"100%s %d $HOME `date` \\\\n"')
  assert.equal(M.gv("a\u0000b"), '"ab"', "NUL cannot be in a GVariant string")
  assert.equal(M.gv("lone \ud800 and \udc00 end"), '"lone  and  end"')
  assert.equal(M.gv("pair \ud83d\ude00 ok"), '"pair \ud83d\ude00 ok"')
})

test("a command is an argument list, so what the user typed is never part of a shell line", () => {
  const message = 'It "works"; $(rm -rf ~) `x`\n%s'
  const argv = M.commitArgs("/work/my repo", message, false)
  same(argv.slice(0, 4), ["gapplication", "action", "dev.gitatlas.GitAtlas", "repo-commit"])
  assert.equal(argv.length, 5)
  assert.equal(argv[4], '("/work/my repo", ' + JSON.stringify(message) + ", false)")
  assert.equal(M.stageArgs("/r", "sp ace;x.txt", true)[4], '("/r", "sp ace;x.txt", true)')
  assert.equal(M.stageArgs("/r", "", false)[4], '("/r", "", false)')
  assert.equal(M.threadArgs("123", true)[4], '("123", true)')
  same(M.noticeArgs("changes", "/r"), ["gapplication", "action", "dev.gitatlas.GitAtlas", "notice", '"changes|/r"'])
  same(M.plainArgs("open-settings"), ["gapplication", "action", "dev.gitatlas.GitAtlas", "open-settings"])
  assert.equal(M.commitArgs("/r", "x".repeat(30000), false)[4].length < 20100, true, "a message is cut to a length")
})

test("the status line says the numbers before the table, per tab", () => {
  const feed = M.parseFeed(feedText({ repos: [{ name: "r", path: "/r", branch: "main", changes: 3, staged: 1, ahead: 2, headHash: "f05b48d99", headSubject: "Add bucket", fetchedAt: NOW - 300000 }] }))
  const repo = feed.repos[0]
  assert.equal(M.statusLine("Changes", feed, repo, NOW), "3 changes · 1 staged · 2 ahead · fetched 5 min ago")
  assert.equal(M.statusLine("Graph", feed, repo, NOW), "main · f05b48d Add bucket")
  assert.equal(M.statusLine("Pulls", feed, repo, NOW), "2 waiting for your review · 1 of yours failing")
  assert.equal(M.statusLine("Inbox", feed, repo, NOW), "3 unread · 1 review request")
  assert.equal(M.statusLine("Changes", feed, null, NOW), "No repository is open in Git Atlas")
  const out = M.parseFeed(feedText({ signedIn: false }))
  assert.equal(M.statusLine("Pulls", out, null, NOW), "Sign in to GitHub in Git Atlas to see pull requests")
})

test("a click on an activity asks for the changes, the graph or an https page, and for nothing else", () => {
  const to = (kind, extra) => M.activityArgs({ kind, repoPath: "/r", body: {}, ...extra })
  assert.equal(to("operation")[4], '"changes|/r"')
  assert.equal(to("push")[4], '"graph|/r"')
  assert.equal(to("checks", { body: { url: "https://github.com/o/r/pull/4" } })[4], '"pull|https://github.com/o/r/pull/4"')
  assert.equal(to("merged", { body: { url: "javascript:alert(1)" } }), null)
  assert.equal(to("reviewRequested", { body: { url: "https://x/" + "a".repeat(600) } }), null)
  assert.equal(to("operation", { repoPath: "" }), null)
  assert.equal(M.activityArgs(null), null)
})

test("every icon the feed can name has a path and an unknown name falls back to the app's", () => {
  const icons = { exports: {} }
  vm.runInNewContext(readFileSync(join(here, "..", "Icons.js"), "utf8").replace(/^\.pragma library\n/, ""), { module: icons })
  for (const name of ["app", "operation", "checks", "passed", "failed", "dotted", "push", "pull", "fetch", "review", "merged", "more", "check", "mute"]) {
    assert.ok(icons.exports.path(name).length > 10, name)
  }
  assert.equal(icons.exports.path("bogus"), icons.exports.path("app"))
})

test("the checks icon of a pull request shows its state by shape: tick, cross, dots", () => {
  assert.equal(M.checksIcon("success"), "passed")
  assert.equal(M.checksIcon("failure"), "failed")
  assert.equal(M.checksIcon("pending"), "dotted")
  assert.equal(M.checksIcon("none"), "dotted")
  assert.equal(M.checksIcon(undefined), "dotted")
  const icons = { exports: {} }
  vm.runInNewContext(readFileSync(join(here, "..", "Icons.js"), "utf8").replace(/^\.pragma library\n/, ""), { module: icons })
  const drawn = ["passed", "failed", "dotted"].map((name) => icons.exports.path(name))
  assert.equal(new Set(drawn).size, 3, "three shapes")
  assert.ok(drawn.every((d) => d !== icons.exports.path("app")), "none of them is the fallback")
})

test("the lines of a graph row are read as short lists, and what is not one is dropped", () => {
  const commit = (lanes) => M.parseFeed(feedText({ repos: [{ name: "r", path: "/r", commits: [{ hash: "h", lanes }] }] })).repos[0].commits[0].lanes
  same(commit([[0, 1, 1, 2, 0], [1, 2, 0, 3, 1], [2, 0, 3, 1, 0]]), [
    { kind: 0, from: 1, to: 1, color: 2, dashed: false },
    { kind: 1, from: 2, to: 0, color: 3, dashed: true },
    { kind: 2, from: 0, to: 3, color: 1, dashed: false },
  ])
  same(commit("no"), [])
  same(commit([["x"], null, [0, 1, 1], "a"]), [])
  same(commit([[9, 500, -4, -1, 0]]), [{ kind: 0, from: 40, to: 0, color: 0, dashed: false }])
  assert.equal(commit(Array.from({ length: 30 }, () => [0, 0, 0, 0, 0])).length, 12, "a row has as many pieces as the feed caps")
})

test("a feed that says the widget is off hides it, and a feed without the key does not", () => {
  const state = (extra) => M.barState(M.parseFeed(feedText(extra)), true)
  assert.equal(state({ widget: false }).mode, "hidden")
  assert.equal(state({}).mode, "rest")
  assert.equal(state({ widget: true }).mode, "rest")
  assert.equal(M.barState(M.parseFeed(feedText({ widget: false })), false).mode, "away", "an app that is gone is away, off or not")
})

test("the tooltips of a pull request row say what each part is, from what the feed holds", () => {
  const pull = { number: 6, title: "Document the feed", repo: "Anoerak/git-atlas", author: "anoerak", checks: "pending", review: "changesRequested", updatedAt: "2026-12-16T00:00:00Z" }
  const tips = M.pullTips(pull, NOW)
  assert.equal(tips.checks, "Checks are running\nChanges requested")
  assert.equal(tips.number, "Pull request #6 in Anoerak/git-atlas")
  assert.equal(tips.title, "Document the feed\nBy anoerak, updated just now")
  assert.equal(tips.meta, "Repository Anoerak/git-atlas\nOpened by anoerak")
})

test("a pull request with no review, no time and no author leaves those lines out", () => {
  const tips = M.pullTips({ number: 2, title: "T", repo: "", author: "", checks: "none", review: "none", updatedAt: "not a time" }, NOW)
  assert.equal(tips.checks, "No checks on this pull request")
  assert.equal(tips.number, "Pull request #2")
  assert.equal(tips.title, "T")
  assert.equal(tips.meta, "")
})

test("every state of the checks and the review has words", () => {
  for (const state of ["success", "failure", "pending", "none", "", "other"]) assert.ok(M.checksWords(state).length > 0)
  assert.equal(M.reviewWords("approved"), "Approved")
  assert.equal(M.reviewWords("required"), "Review required")
  assert.equal(M.reviewWords("none"), "")
})

test("the tooltips of an inbox row use GitHub's reason in plain words", () => {
  const thread = { title: "Fix the build", repo: "a/b", reason: "review_requested", subjectType: "PullRequest", unread: true, updatedAt: "2026-12-15T21:00:30Z" }
  const tips = M.threadTips(thread, NOW)
  assert.equal(tips.dot, "Unread")
  assert.equal(tips.title, "Fix the build\nPull request in a/b")
  assert.equal(tips.meta, "You were asked to review it\nUpdated 3 h ago")
  assert.equal(M.reasonWords("some_new_reason"), "some new reason")
  assert.equal(M.threadTips({ ...thread, unread: false, subjectType: "Weird" }, NOW).dot, "Read")
})

test("the tooltips of a pill say what its icon and count mean", () => {
  const checks = { kind: "checks", title: "Checks running", subtitle: "#6 Document", repo: "git-atlas", count: "3/5", body: { passed: 2, failed: 1, pending: 2 } }
  const tips = M.activityTips(checks)
  assert.equal(tips.icon, "Checks on one of your pull requests")
  assert.equal(tips.count, "3 of 5 checks finished, 1 failed")
  assert.equal(tips.text, "Checks running\n#6 Document\nIn git-atlas")
  const stopped = M.activityTips({ kind: "operation", title: "Rebase stopped", subtitle: "", repo: "", count: "1", body: {} })
  assert.equal(stopped.count, "1 file in conflict")
  assert.equal(stopped.text, "Rebase stopped")
  assert.equal(M.activityTips({ kind: "push", title: "Pushing", subtitle: "main", repo: "r", count: undefined, body: {} }).count, "")
  assert.equal(M.activityTips({ kind: "unknown", title: "Something", subtitle: "", repo: "", body: {} }).icon, "Something")
})

const stoppedRepo = (extra = {}) => ({ name: "harbor", path: "/work/harbor", operation: "rebase", step: 2, total: 5, conflicts: ["src/client.rs", "README.md"], ...extra })
const stoppedFeed = (repo, body = {}) => M.parseFeed(feedText({
  repos: [repo],
  activities: [{ id: "op", kind: "operation", repoPath: repo.path, title: "Rebase stopped", body: { onto: "main", stoppedHash: "f05b48d", stoppedSubject: "Add the retry budget", ...body } }],
}))

test("the card shows nothing for a repository where nothing is stopped", () => {
  const feed = M.parseFeed(feedText({ repos: [{ name: "r", path: "/r" }] }))
  assert.equal(M.operationView(feed, feed.repos[0]), null)
  assert.equal(M.operationView(null, null), null)
})

test("a rebase stopped on a conflict shows its steps, the commit, the files and no way to continue", () => {
  const feed = stoppedFeed(stoppedRepo())
  const view = M.operationView(feed, feed.repos[0])
  assert.equal(view.title, "A rebase is in progress")
  same(view.segments, ["done", "stuck", "todo", "todo", "todo"])
  assert.equal(view.stuck, true)
  assert.equal(view.canContinue, false)
  assert.equal(view.stoppedHash, "f05b48d")
  assert.equal(view.stoppedSubject, "Add the retry budget")
  assert.equal(view.detail, "Step 2 of 5, onto main. 2 files in conflict. Resolve them in your editor, then stage them.")
  same(view.files, [{ path: "src/client.rs", name: "client.rs", dir: "src" }, { path: "README.md", name: "README.md", dir: "" }])
  assert.equal(view.more, 0)
})

test("once the files are staged the step is the current one and Continue is open", () => {
  const feed = stoppedFeed(stoppedRepo({ conflicts: [] }))
  const view = M.operationView(feed, feed.repos[0])
  same(view.segments, ["done", "now", "todo", "todo", "todo"])
  assert.equal(view.canContinue, true)
  assert.equal(view.detail, "Step 2 of 5, onto main. No file is in conflict.")
})

test("only five files show and the rest are counted; a merge has no steps", () => {
  const paths = Array.from({ length: 9 }, (_, n) => "f" + n + ".txt")
  const feed = stoppedFeed(stoppedRepo({ operation: "merge", step: 0, total: 0, conflicts: paths }))
  const view = M.operationView(feed, feed.repos[0])
  assert.equal(view.files.length, 5)
  assert.equal(view.more, 4)
  same(view.segments, [])
  assert.equal(view.fraction, 0)
  assert.equal(view.title, "A merge is in progress")
  assert.equal(view.detail, "9 files in conflict. Resolve them in your editor, then stage them.")
})

test("a long rebase is one bar, and a bad body is cut or ignored", () => {
  const feed = stoppedFeed(stoppedRepo({ step: 61, total: 120 }), { onto: 5, stoppedSubject: "s".repeat(400), stoppedHash: { no: 1 } })
  const view = M.operationView(feed, feed.repos[0])
  same(view.segments, [])
  assert.equal(view.fraction, 0.5)
  assert.equal(view.stoppedHash, "")
  assert.ok(view.stoppedSubject.length <= 120)
  assert.ok(!view.detail.includes("onto"))
})

test("each operation has its own whole sentences, and a word git does not use shows no block", () => {
  const viewOf = (operation) => {
    const feed = stoppedFeed(stoppedRepo({ operation }))
    return M.operationView(feed, feed.repos[0])
  }
  for (const kind of ["merge", "rebase", "cherry-pick", "revert"]) {
    const view = viewOf(kind)
    assert.equal(view.kind, kind)
    assert.equal(view.title, "A " + kind + " is in progress")
    assert.equal(view.continueTip, "Continue the " + kind)
    assert.equal(view.abortLabel, "Abort " + kind)
    assert.equal(view.abortTip, "Abort the " + kind + ". Git Atlas asks first.")
  }
  for (const other of ["bisect", "constructor", "__proto__"]) assert.equal(viewOf(other), null, other)
})

test("Continue and Abort ask the app by action with the folder as plain data", () => {
  same(M.continueArgs("/work/har bor"), ["gapplication", "action", "dev.gitatlas.GitAtlas", "continue-operation", '"/work/har bor"'])
  assert.equal(M.abortArgs('/w/"x"')[3], "abort-operation")
  assert.equal(M.abortArgs('/w/"x"')[4], '"/w/\\"x\\""')
})

test("a stopped step is told from a done one by its word", () => {
  same(M.segmentStates(1, 3, false), ["now", "todo", "todo"])
  same(M.segmentStates(3, 3, true), ["done", "done", "stuck"])
})

test("how long a run has gone on is told in seconds, minutes and hours, and not before it began", () => {
  assert.equal(M.elapsedText(1000, 13000), "12 s")
  assert.equal(M.elapsedText(0, 13000), "")
  assert.equal(M.elapsedText(5000, 1000), "")
  assert.equal(M.elapsedText(0 + 1, 65001), "1 min 05 s")
  assert.equal(M.elapsedText(1, 3723001), "1 h 02 min")
})

const lead = (activities) => M.leadView(M.parseFeed(feedText({ activities })).activities)

test("the lead is the first activity that is not a stopped operation", () => {
  assert.equal(lead([]), null)
  assert.equal(lead([{ id: "o", kind: "operation", title: "Rebase stopped" }]), null)
  const view = lead([{ id: "o", kind: "operation", title: "Rebase stopped" }, { id: "p", kind: "push", title: "Pushing", subtitle: "main to origin", icon: "push", tint: "info", body: { startedAt: 5000, branch: "main", remote: "origin" } }])
  assert.equal(view.kind, "push")
  same(view.lines, ["main to origin"])
  assert.equal(view.startedAt, 5000)
})

test("checks show their number, title, repository and a bar by outcome", () => {
  const view = lead([{ id: "c", kind: "checks", title: "Checks running", icon: "checks", tint: "running", body: { number: 7, title: "Add it", repo: "o/r", url: "https://github.com/o/r/pull/7", passed: 3, failed: 1, pending: 2 } }])
  same(view.lines, ["#7 Add it", "o/r"])
  same(view.bar, [{ tint: "success", n: 3 }, { tint: "alert", n: 1 }, { tint: "running", n: 2 }])
  assert.equal(view.words, "4 of 6 checks finished, 1 failed")
  assert.equal(view.startedAt, 0)
  assert.equal(view.args[4], '"pull|https://github.com/o/r/pull/7"')
  const passed = lead([{ id: "c", kind: "checks", title: "Checks passed", icon: "passed", tint: "success", body: { number: 7, title: "Add it", repo: "o/r", passed: 5, failed: 0, pending: 0 } }])
  assert.equal(passed.words, "5 of 5 checks passed")
  assert.equal(passed.tint, "success")
  const translated = lead([{ id: "c", kind: "checks", title: "Contr\u00f4les r\u00e9ussis", icon: "passed", tint: "success", body: { number: 7, title: "Add it", repo: "o/r", passed: 5, failed: 0, pending: 0 } }])
  assert.equal(translated.words, "5 of 5 checks passed", "the words follow the icon, not the wording of the title")
})

test("a merged or requested pull request names its author, branch and repository; bad values are dropped", () => {
  const view = lead([{ id: "m", kind: "merged", title: "Merged", icon: "merged", tint: "success", body: { number: 9, title: "Fix it", repo: "o/r", author: "devon", branch: "fix" } }])
  same(view.lines, ["#9 Fix it", "by devon · fix · o/r"])
  const bad = lead([{ id: "m", kind: "reviewRequested", title: "Review", body: { number: "x", title: 5, author: { a: 1 } } }])
  same(bad.lines, [])
  assert.equal(bad.args, null)
})

const pullRow = { number: 12, title: "Add the views", repo: "octo/harbor", url: "https://github.com/octo/harbor/pull/12", author: "mira", section: "review", checks: "success", review: "none", updatedAt: "2026-12-16T00:00:00Z" }
const threadRow = { id: "t1", repo: "octo/harbor", title: "A thread", reason: "mention", unread: true, url: "https://github.com/octo/harbor/issues/3" }
const repoRow = { name: "harbor", path: "/work/harbor" }
const labelsOf = (menu) => plain(menu).map((item) => (item.separator ? "---" : item.label))

test("the menu of a pull request is the app's, as far as a card can do it", () => {
  const menu = M.pullMenu(pullRow)
  same(labelsOf(menu), ["Open on GitHub", "Show in Git Atlas", "---", "Copy Link", "Copy Reference"])
  same(menu[0].argv, M.noticeArgs("web", pullRow.url))
  same(menu[1].argv, M.noticeArgs("pull", pullRow.url))
  same(menu[3].argv, ["wl-copy", "--", pullRow.url])
  same(menu[4].argv, ["wl-copy", "--", "octo/harbor#12"])
  same(menu.map((item) => !!item.show), [true, true, false, false, false])
  same(M.pullMenu(null), [])
})

test("the menu of an inbox thread opens it, settles it and copies its link", () => {
  const menu = M.threadMenu(threadRow)
  same(labelsOf(menu), ["Open on GitHub", "---", "Done", "Mute", "---", "Copy Link"])
  same(menu[2].argv, M.threadArgs("t1", false))
  same(menu[3].argv, M.threadArgs("t1", true))
  same(menu[5].argv, ["wl-copy", "--", threadRow.url])
  same(labelsOf(M.threadMenu({ ...threadRow, url: "" })), ["Done", "Mute"])
  same(M.threadMenu({ ...threadRow, id: "" }).filter((item) => item.label === "Done"), [])
})

test("the menu of a commit shows it in the graph and copies its hash or subject", () => {
  const menu = M.commitMenu({ hash: "abc123", subject: "Fix the thing" }, repoRow)
  same(labelsOf(menu), ["Show in Graph", "---", "Copy Commit Hash", "Copy Subject"])
  same(menu[0].argv, M.noticeArgs("graph", "/work/harbor"))
  same(menu[2].argv, ["wl-copy", "--", "abc123"])
  same(menu[3].argv, ["wl-copy", "--", "Fix the thing"])
  same(M.commitMenu(null, repoRow), [])
  same(labelsOf(M.commitMenu({ hash: "a", subject: "" }, repoRow)), ["Show in Graph", "---", "Copy Commit Hash"])
})

test("the menu of a file stages or unstages it, except one in conflict, and copies its path", () => {
  const stage = (group) => M.fileMenu({ path: "src/a.rs", group }, repoRow)
  same(labelsOf(stage("changed")), ["Stage", "Show in Git Atlas", "---", "Copy Path"])
  same(labelsOf(stage("untracked"))[0], "Stage")
  same(labelsOf(stage("staged"))[0], "Unstage")
  same(labelsOf(stage("conflicted")), ["Show in Git Atlas", "---", "Copy Path"])
  same(stage("changed")[0].argv, M.stageArgs("/work/harbor", "src/a.rs", true))
  same(stage("staged")[0].argv, M.stageArgs("/work/harbor", "src/a.rs", false))
  same(stage("changed")[3].argv, ["wl-copy", "--", "src/a.rs"])
  assert.equal(stage("changed")[1].show, true)
})

test("only an https address is opened, and an address that is not one leaves nothing to open or copy", () => {
  for (const url of ["http://github.com/o/r/pull/1", "javascript:alert(1)", "file:///etc/passwd", "", undefined, `https://${"a".repeat(600)}`]) {
    const menu = M.pullMenu({ ...pullRow, url })
    assert.ok(!menu.some((item) => item.label === "Open on GitHub" || item.label === "Show in Git Atlas" || item.label === "Copy Link"), String(url).slice(0, 30))
  }
  same(labelsOf(M.pullMenu({ ...pullRow, url: "ftp://x" })), ["Copy Reference"])
})

test("the text to copy is one word of the command: a dash, a quote, a newline or a NUL in it stays text", () => {
  same(M.copyArgs("--help"), ["wl-copy", "--", "--help"])
  same(M.copyArgs("it's \"a\"\n$(x) `y`"), ["wl-copy", "--", "it's \"a\"\n$(x) `y`"])
  same(M.copyArgs("a\u0000b"), ["wl-copy", "--", "ab"])
  assert.equal(M.copyArgs("x".repeat(9000))[2].length, 2000)
  same(M.fileMenu({ path: "", group: "changed" }, repoRow).filter((item) => item.label === "Copy Path"), [])
})
