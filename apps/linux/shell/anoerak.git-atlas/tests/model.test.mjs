// Runs the logic of the widget under node: `node --test shell/anoerak.git-atlas/tests` from apps/linux.
import { test } from "node:test"
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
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
  for (const name of ["app", "operation", "checks", "passed", "failed", "dotted", "push", "review", "merged", "more", "check", "mute"]) {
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
