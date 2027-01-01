// The words of the card go through the translator of the host. Run with the logic tests: `node --test shell/anoerak.git-atlas/tests`.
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

const NOW = Date.parse("2026-12-16T00:01:00Z")
const feedText = (extra = {}) => JSON.stringify({
  version: 1, running: true, signedIn: true, login: "mira", generatedAt: "2026-12-16T00:00:30Z",
  needs: { total: 5, reviews: 2, failing: 1, changesRequested: 1 }, inbox: { unread: 3, reviewRequested: 1, ciFailures: 0 },
  pulls: [], threads: [], activities: [], repos: [], ...extra,
})
const mark = (text) => "\u00ab" + text + "\u00bb"

test("every sentence of the card goes through the translator, whole, with its places filled", () => {
  M.setTranslator(mark, (one, many, n) => mark(n === 1 ? one : many))
  try {
    const seen = []
    const note = (...texts) => seen.push(...texts.flat(2).filter((text) => typeof text === "string" && text !== ""))
    const files = ["conflicted", "staged", "changed", "untracked"].map((group, i) => ({ path: "src/f" + i + ".rs", group, status: "M" }))
    const repo = {
      name: "r", path: "/r", branch: "main", ahead: 1, behind: 2, changes: 4, staged: 1, headHash: "abcdef123456", headSubject: "Add it",
      fetchedAt: NOW - 120000, operation: "rebase", step: 2, total: 5, conflicts: ["a/b.rs", "c.rs"], files,
    }
    const pull = { number: 7, title: "Add it", repo: "o/r", url: "https://github.com/o/r/pull/7", author: "devon", checks: "success", review: "approved", updatedAt: "2026-12-15T23:00:00Z" }
    const reasons = ["review_requested", "mention", "team_mention", "assign", "author", "comment", "ci_activity", "state_change", "subscribed", "manual", "invitation", "security_alert", "security_advisory_credit"]
    const subjects = ["PullRequest", "Issue", "Commit", "Release", "Discussion", "CheckSuite"]
    const threads = reasons.map((reason, i) => ({ id: "t" + i, repo: "o/r", title: "T", reason, subjectType: subjects[i % subjects.length], unread: i % 2 === 0, updatedAt: "2026-12-15T23:00:00Z", url: "https://github.com/o/r/issues/1" }))
    const activities = [
      { id: "o", kind: "operation", repoPath: "/r", title: "Rebase stopped", count: "2", icon: "operation", body: { onto: "main" } },
      { id: "c1", kind: "checks", title: "Checks failing", icon: "checks", count: "3/5", body: { number: 7, title: "x", repo: "o/r", passed: 2, failed: 1, pending: 2 } },
      { id: "c2", kind: "checks", title: "Checks running", icon: "checks", count: "2/5", body: { number: 7, title: "x", repo: "o/r", passed: 2, failed: 0, pending: 3 } },
      { id: "c3", kind: "checks", title: "Checks passed", icon: "passed", count: "5/5", body: { number: 7, title: "x", repo: "o/r", passed: 5, failed: 0, pending: 0 } },
      { id: "p", kind: "push", repo: "r", title: "Pushing", icon: "push", body: { branch: "main", remote: "origin" } },
      { id: "s", kind: "sync", repo: "r", title: "Fetching", icon: "sync", body: { branch: "main", remote: "origin" } },
      { id: "m", kind: "merged", title: "Merged", icon: "merged", body: { number: 9, title: "Fix", author: "devon", branch: "fix", repo: "o/r" } },
      { id: "q", kind: "reviewRequested", title: "Review requested", icon: "review", body: { number: 9, title: "Fix", author: "devon", branch: "fix", repo: "o/r" } },
    ]
    const feed = M.parseFeed(feedText({ pulls: [pull], threads, activities, repos: [repo] }))
    const signedOut = M.parseFeed(feedText({ signedIn: false }))
    const quiet = M.parseFeed(feedText({ needs: { total: 0 } }))

    note(M.tooltip(feed, { mode: "away" }), M.tooltip(feed, { mode: "rest" }), M.tooltip(quiet, { mode: "rest" }))
    for (const tab of M.TABS) {
      const bare = { ...feed.repos[0], branch: "", headHash: "" }
      note(M.tabLabel(tab), M.statusLine(tab, feed, tab === "Graph" ? bare : feed.repos[0], NOW), M.statusLine(tab, signedOut, null, NOW), M.statusLine(tab, feed, null, NOW))
    }
    note(M.commitReason(null, "", false), M.commitReason(feed.repos[0], "", false), M.commitReason({ staged: 0 }, "x", false), M.commitReason(feed.repos[0], "x".repeat(20001), false))
    note(M.pullTips(feed.pulls[0], NOW), M.pullTips({ number: 1, title: "t", repo: "", author: "", checks: "pending", review: "required", updatedAt: "" }, NOW))
    for (const state of ["success", "failure", "pending", ""]) note(M.checksWords(state))
    for (const state of ["approved", "changesRequested", "required"]) note(M.reviewWords(state))
    for (const thread of feed.threads) note(M.threadTips(thread, NOW))
    for (const item of feed.activities) note(M.activityTips(item))
    for (const item of feed.activities) {
      const view = M.leadView([item])
      if (!view) continue
      note(view.words)
      if (["push", "sync", "merged", "reviewRequested"].includes(item.kind)) note(view.lines.at(-1))
    }
    for (const seconds of [3, 75, 3725]) note(M.elapsedText(NOW - seconds * 1000, NOW))
    for (const seconds of [10, 600, 7200, 200000]) note(M.ago(seconds))
    const operation = M.operationView(feed, feed.repos[0])
    note(operation.title, operation.continueTip, operation.abortLabel, operation.abortTip, operation.detail)
    note(M.groupedFiles(feed.repos[0]).map((group) => group.label))
    for (const menu of [M.pullMenu(feed.pulls[0]), M.threadMenu(feed.threads[0]), M.commitMenu(feed.repos[0].commits[0] || { hash: "h", subject: "s" }, feed.repos[0]), M.fileMenu(files[1], feed.repos[0]), M.fileMenu(files[2], feed.repos[0])]) {
      note(menu.filter((entry) => !entry.separator).map((entry) => entry.label))
    }

    assert.ok(seen.length > 60, "only " + seen.length + " texts were looked at")
    for (const text of seen) {
      assert.ok(text.includes("\u00ab"), "not translated: " + JSON.stringify(text))
      assert.ok(!/\{\w+\}/.test(text), "a place was left unfilled: " + JSON.stringify(text))
    }
  } finally {
    M.setTranslator()
  }
})

test("a translator replaces the whole sentence and the plural form follows the count", () => {
  const french = {
    "{count} min ago": "il y a {count} min",
    "Step {step} of {total}, onto {onto}.": "\u00c9tape {step} sur {total}, vers {onto}.",
  }
  const plurals = {
    "{count} file in conflict": ["{count} fichier en conflit", "{count} fichiers en conflit"],
    "{count} file in conflict.": ["{count} fichier en conflit.", "{count} fichiers en conflit."],
  }
  M.setTranslator((text) => french[text] || text, (one, many, n) => (plurals[one] ? plurals[one][n > 1 ? 1 : 0] : n === 1 ? one : many))
  try {
    assert.equal(M.ago(300), "il y a 5 min")
    const feed = M.parseFeed(feedText({
      activities: [{ id: "o", kind: "operation", repoPath: "/r", body: { onto: "main" } }],
      repos: [{ name: "r", path: "/r", operation: "rebase", step: 2, total: 5, conflicts: ["a"] }],
    }))
    assert.equal(M.operationView(feed, feed.repos[0]).detail, "\u00c9tape 2 sur 5, vers main. 1 fichier en conflit. Resolve them in your editor, then stage them.")
    assert.equal(M.trn(1, "{count} file in conflict", "{count} files in conflict"), "1 fichier en conflit")
    assert.equal(M.trn(3, "{count} file in conflict", "{count} files in conflict"), "3 fichiers en conflit")
    assert.equal(M.tr("Not in the catalog {x}", { x: 1 }), "Not in the catalog 1", "a text the translator does not know stays English")
  } finally {
    M.setTranslator()
  }
  assert.equal(M.ago(300), "5 min ago", "without a translator the English stays")
})

test("a place that is not given is left as it is, and a value cannot open another place", () => {
  assert.equal(M.fill("{a} and {b}", { a: "{b}" }), "{b} and {b}")
  assert.equal(M.fill("{a}", {}), "{a}")
  assert.equal(M.fill("{toString}", {}), "{toString}")
})

test("each part of the host adds its translator under its own token, and the one before it carries on when it goes", () => {
  const a = {}
  const b = {}
  M.addTranslator(a, (text) => "A:" + text)
  M.addTranslator(b, (text) => "B:" + text)
  try {
    assert.equal(M.tr("x"), "B:x", "the latest is used")
    M.removeTranslator(b)
    assert.equal(M.tr("x"), "A:x", "the one before comes back")
    M.addTranslator(a, (text) => "A2:" + text)
    assert.equal(M.tr("x"), "A2:x", "the same token replaces its own translator")
    M.removeTranslator(a)
    assert.equal(M.tr("x"), "x", "with none left the English stays")
    assert.equal(M.trn(2, "{count} file", "{count} files"), "2 files")
  } finally {
    M.setTranslator()
  }
})
