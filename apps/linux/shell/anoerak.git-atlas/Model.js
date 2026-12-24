.pragma library

// The logic of the widget, with no QML in it so that node can run it: reading the feed, the state of the bar, the texts of the card
// and the commands it sends. The feed is a file any program of the user's could have written, so nothing in it is trusted: every
// value is checked, cut to a length and given a default before a view sees it.

var APP = "dev.gitatlas.GitAtlas"
var MAX_TEXT = 300
var MAX_MESSAGE = 20000
var STALE_MS = 150000
var CAPS = { pulls: 8, threads: 6, repos: 8, files: 40, commits: 30, activities: 8, refs: 4, conflicts: 40, lanes: 12 }
var TINTS = ["alert", "running", "info", "success"]
var GROUPS = [
  { key: "conflicted", label: "Conflicted" },
  { key: "staged", label: "Staged" },
  { key: "changed", label: "Changed" },
  { key: "untracked", label: "Untracked" }
]

function text(value, max) {
  if (typeof value !== "string") return ""
  return value.length > (max || MAX_TEXT) ? value.slice(0, (max || MAX_TEXT) - 1) + "…" : value
}

function count(value) {
  return typeof value === "number" && isFinite(value) && value >= 0 ? Math.floor(value) : 0
}

function list(value, cap, each) {
  if (!Array.isArray(value)) return []
  var out = []
  for (var i = 0; i < value.length && out.length < cap; i++) {
    var item = value[i]
    if (item && typeof item === "object") out.push(each(item))
  }
  return out
}

function optional(value) {
  return typeof value === "string" && value !== "" ? text(value) : ""
}

function activity(item) {
  return {
    id: text(item.id),
    kind: text(item.kind, 40),
    repo: text(item.repo, 80),
    repoPath: optional(item.repoPath),
    title: text(item.title, 120),
    subtitle: text(item.subtitle, 200),
    icon: text(item.icon, 20),
    count: optional(item.count),
    tint: TINTS.indexOf(item.tint) >= 0 ? item.tint : "info",
    urgency: count(item.urgency),
    until: typeof item.until === "number" ? item.until : 0,
    body: item.body && typeof item.body === "object" ? item.body : {}
  }
}

function repo(item) {
  return {
    name: text(item.name, 80),
    path: text(item.path, 1000),
    branch: optional(item.branch),
    ahead: count(item.ahead),
    behind: count(item.behind),
    changes: count(item.changes),
    staged: count(item.staged),
    headHash: optional(item.headHash),
    headSubject: optional(item.headSubject),
    fetchedAt: typeof item.fetchedAt === "number" ? item.fetchedAt : 0,
    operation: optional(item.operation),
    step: count(item.step),
    total: count(item.total),
    failure: optional(item.failure),
    prNumber: count(item.prNumber),
    prReview: optional(item.prReview),
    conflicts: Array.isArray(item.conflicts) ? item.conflicts.slice(0, CAPS.conflicts).map(function (path) { return text(path, 1000) }) : [],
    files: list(item.files, CAPS.files, function (file) {
      return {
        path: text(file.path, 1000),
        group: GROUPS.some(function (g) { return g.key === file.group }) ? file.group : "changed",
        status: typeof file.status === "string" ? file.status.slice(0, 1) : "",
        additions: typeof file.additions === "number" ? count(file.additions) : -1,
        deletions: typeof file.deletions === "number" ? count(file.deletions) : -1
      }
    }),
    commits: list(item.commits, CAPS.commits, function (commit) {
      return {
        hash: text(commit.hash, 64),
        subject: text(commit.subject, 200),
        author: text(commit.author, 80),
        time: typeof commit.time === "number" ? commit.time : 0,
        refs: Array.isArray(commit.refs) ? commit.refs.slice(0, CAPS.refs).map(function (ref) { return text(ref, 60) }) : [],
        column: count(commit.column),
        color: count(commit.color),
        merge: commit.merge === true,
        lanes: lanes(commit.lanes)
      }
    })
  }
}

/// The lines of a graph row as [kind, from, to, color, dashed] lists: kind 0 runs through, 1 comes into the dot, 2 leaves it.
function lanes(value) {
  if (!Array.isArray(value)) return []
  return value.slice(0, CAPS.lanes).filter(function (piece) { return Array.isArray(piece) && piece.length >= 4 }).map(function (piece) {
    return {
      kind: piece[0] === 1 || piece[0] === 2 ? piece[0] : 0,
      from: count(piece[1]) > 40 ? 40 : count(piece[1]),
      to: count(piece[2]) > 40 ? 40 : count(piece[2]),
      color: typeof piece[3] === "number" && piece[3] >= 0 ? Math.floor(piece[3]) : 0,
      dashed: piece[4] === 1
    }
  })
}

/// The feed as the views read it, or null when the text is not a feed this widget knows (another version, not JSON).
function parseFeed(raw) {
  var data
  try { data = JSON.parse(String(raw || "")) } catch (e) { return null }
  if (!data || typeof data !== "object" || data.version !== 1) return null
  var needs = data.needs || {}
  var inbox = data.inbox || {}
  return {
    running: data.running === true,
    // The user turned the widget off in the app's Settings: it hides itself while the app says so.
    widget: data.widget !== false,
    signedIn: data.signedIn === true,
    login: optional(data.login),
    generatedAt: typeof data.generatedAt === "string" ? Date.parse(data.generatedAt) || 0 : 0,
    needs: { total: count(needs.total), reviews: count(needs.reviews), failing: count(needs.failing), changesRequested: count(needs.changesRequested) },
    inbox: { unread: count(inbox.unread), reviewRequested: count(inbox.reviewRequested), ciFailures: count(inbox.ciFailures) },
    pulls: list(data.pulls, CAPS.pulls, function (pull) {
      return {
        number: count(pull.number), title: text(pull.title, 200), repo: text(pull.repo, 120), url: text(pull.url, 500),
        author: text(pull.author, 80), section: pull.section === "review" ? "review" : "mine", checks: text(pull.checks, 20),
        review: text(pull.review, 30), updatedAt: text(pull.updatedAt, 30)
      }
    }),
    threads: list(data.threads, CAPS.threads, function (thread) {
      return {
        id: text(thread.id, 100), repo: text(thread.repo, 120), title: text(thread.title, 200), reason: text(thread.reason, 40),
        subjectType: text(thread.subjectType, 40), unread: thread.unread === true, updatedAt: text(thread.updatedAt, 30), url: text(thread.url, 500)
      }
    }),
    activities: list(data.activities, CAPS.activities, activity),
    repos: list(data.repos, CAPS.repos, repo)
  }
}

/// Whether the app is there to answer: it says it runs and its last write is recent (a crash leaves "running" true).
function isLive(feed, nowMs) {
  return !!feed && feed.running && feed.generatedAt > 0 && nowMs - feed.generatedAt < STALE_MS
}

/// What the bar shows: "away" when the app is not there, "rest" with the count of what needs the user, "pill" with the two most
/// urgent activities (the left one speaks, the right one is only an icon and a count).
function barState(feed, live) {
  if (!feed || !live) return { mode: "away", count: 0, left: null, right: null, text: "", alert: false }
  if (!feed.widget) return { mode: "hidden", count: 0, left: null, right: null, text: "", alert: false }
  var found = feed.activities
  if (found.length === 0) return { mode: "rest", count: feed.needs.total, left: null, right: null, text: "", alert: false }
  var left = found[0]
  return {
    mode: "pill",
    count: feed.needs.total,
    left: left,
    right: found.length > 1 ? found[1] : null,
    text: left.subtitle ? left.title + " · " + left.subtitle : left.title,
    alert: left.tint === "alert"
  }
}

function plural(n, one, many) {
  return n + " " + (n === 1 ? one : many)
}

function tooltip(feed, state) {
  if (state.mode === "away") return "Git Atlas is not running"
  if (state.mode === "pill") return state.text
  var n = feed.needs
  if (n.total === 0) return "Nothing needs you"
  var parts = []
  if (n.reviews) parts.push(plural(n.reviews, "review asked", "reviews asked"))
  if (n.failing) parts.push(plural(n.failing, "pull request failing", "pull requests failing"))
  if (n.changesRequested) parts.push(plural(n.changesRequested, "with changes requested", "with changes requested"))
  if (feed.inbox.unread) parts.push(plural(feed.inbox.unread, "unread", "unread"))
  return plural(n.total, "thing needs you", "things need you") + (parts.length ? ": " + parts.join(", ") : "")
}

function ago(seconds) {
  if (!(seconds >= 0)) return ""
  if (seconds < 60) return "just now"
  if (seconds < 3600) return Math.floor(seconds / 60) + " min ago"
  if (seconds < 86400) return Math.floor(seconds / 3600) + " h ago"
  return Math.floor(seconds / 86400) + " d ago"
}

// The words of the tooltips. Each says what the thing under the pointer is, from what the feed holds: nothing is made up, and a
// value the feed does not give leaves its line out.

function checksWords(state) {
  if (state === "success") return "All checks passed"
  if (state === "failure") return "Some checks failed"
  if (state === "pending") return "Checks are running"
  return "No checks on this pull request"
}

// The glyph of a pull request's checks. The state is in its shape as well as its colour: a tick, a cross, or a ring of dots while they
// run or when there are none, as the macOS app draws them.
function checksIcon(state) {
  if (state === "success") return "passed"
  if (state === "failure") return "failed"
  return "dotted"
}

function reviewWords(state) {
  if (state === "approved") return "Approved"
  if (state === "changesRequested") return "Changes requested"
  if (state === "required") return "Review required"
  return ""
}

var REASONS = {
  review_requested: "You were asked to review it", mention: "You were mentioned", team_mention: "Your team was mentioned",
  assign: "It was assigned to you", author: "You opened it", comment: "Someone commented", ci_activity: "A check run finished",
  state_change: "Its state changed", subscribed: "You are watching it", manual: "You subscribed to it", invitation: "You were invited",
  security_alert: "A security alert", security_advisory_credit: "You were credited in a security advisory"
}

function reasonWords(reason) { return REASONS[reason] || String(reason || "").replace(/_/g, " ") }

var SUBJECTS = { PullRequest: "Pull request", Issue: "Issue", Commit: "Commit", Release: "Release", Discussion: "Discussion", CheckSuite: "Check suite" }

function updated(iso, nowMs) {
  var at = Date.parse(iso)
  return isNaN(at) ? "" : "updated " + ago(Math.max(0, (nowMs - at) / 1000))
}

/// The four tooltips of a row of the Pulls tab: the checks icon, the number, the title and the repository with its author.
function pullTips(pull, nowMs) {
  var review = reviewWords(pull.review)
  var when = updated(pull.updatedAt, nowMs)
  return {
    checks: checksWords(pull.checks) + (review ? "\n" + review : ""),
    number: "Pull request #" + pull.number + (pull.repo ? " in " + pull.repo : ""),
    title: pull.title + (pull.author || when ? "\n" + [pull.author ? "By " + pull.author : "", when].filter(Boolean).join(", ") : ""),
    meta: (pull.repo ? "Repository " + pull.repo : "") + (pull.author ? "\nOpened by " + pull.author : "")
  }
}

/// The tooltips of a row of the Inbox tab: the dot, the title and the repository with the reason.
function threadTips(thread, nowMs) {
  var kind = SUBJECTS[thread.subjectType] || ""
  var when = updated(thread.updatedAt, nowMs)
  return {
    dot: thread.unread ? "Unread" : "Read",
    title: thread.title + (kind ? "\n" + kind + (thread.repo ? " in " + thread.repo : "") : ""),
    meta: reasonWords(thread.reason) + (when ? "\n" + when.charAt(0).toUpperCase() + when.slice(1) : "")
  }
}

var KIND_WORDS = {
  operation: "Git stopped half way and waits for you to finish it", push: "A push is running", checks: "Checks on one of your pull requests",
  merged: "A pull request was merged", reviewRequested: "Someone asked you to review a pull request"
}

/// The tooltips of a pill of the card: its icon, its count and its text.
function activityTips(activity) {
  var count = ""
  var body = activity.body || {}
  if (activity.count && activity.kind === "operation") count = activity.count + (activity.count === "1" ? " file" : " files") + " in conflict"
  else if (activity.count && activity.kind === "checks" && typeof body.passed === "number") {
    var done = body.passed + (body.failed || 0)
    count = done + " of " + (done + (body.pending || 0)) + " checks finished" + (body.failed ? ", " + body.failed + " failed" : "")
  }
  return {
    icon: KIND_WORDS[activity.kind] || activity.title,
    count: count,
    text: activity.title + (activity.subtitle ? "\n" + activity.subtitle : "") + (activity.repo ? "\nIn " + activity.repo : "")
  }
}

/// The repository the card shows: the one that was asked for by path, else the first with an operation stopped, else the first.
function pickRepo(feed, path) {
  if (!feed || feed.repos.length === 0) return null
  for (var i = 0; i < feed.repos.length; i++) if (feed.repos[i].path === path) return feed.repos[i]
  for (var j = 0; j < feed.repos.length; j++) if (feed.repos[j].operation) return feed.repos[j]
  return feed.repos[0]
}

var TABS = ["Graph", "Changes", "Pulls", "Inbox"]

function badge(feed, tab, repoItem) {
  if (!feed) return 0
  if (tab === "Changes") return repoItem ? repoItem.changes : 0
  if (tab === "Pulls") return feed.needs.reviews + feed.needs.failing + feed.needs.changesRequested
  if (tab === "Inbox") return feed.inbox.unread
  return 0
}

/// The line under the header, as the apps have it: what is shown, in numbers, before the table.
function statusLine(tab, feed, repoItem, nowMs) {
  if (!feed) return ""
  if (tab === "Pulls") {
    if (!feed.signedIn) return "Sign in to GitHub in Git Atlas to see pull requests"
    return plural(feed.needs.reviews, "waiting for your review", "waiting for your review") + " · " + plural(feed.needs.failing, "of yours failing", "of yours failing")
  }
  if (tab === "Inbox") {
    if (!feed.signedIn) return "Sign in to GitHub in Git Atlas to see notifications"
    return plural(feed.inbox.unread, "unread", "unread") + " · " + plural(feed.inbox.reviewRequested, "review request", "review requests")
  }
  if (!repoItem) return "No repository is open in Git Atlas"
  if (tab === "Graph") {
    var head = repoItem.headHash ? repoItem.headHash.slice(0, 7) + (repoItem.headSubject ? " " + repoItem.headSubject : "") : "no commits yet"
    return (repoItem.branch || "detached HEAD") + " · " + head
  }
  var bits = [plural(repoItem.changes, "change", "changes"), repoItem.staged + " staged"]
  if (repoItem.ahead) bits.push(repoItem.ahead + " ahead")
  if (repoItem.behind) bits.push(repoItem.behind + " behind")
  if (repoItem.fetchedAt > 0) bits.push("fetched " + ago((nowMs - repoItem.fetchedAt) / 1000))
  return bits.join(" · ")
}

/// Why the Commit button is off, as the commit box of the apps says it; empty when it may be pressed.
function commitReason(repoItem, message, amend) {
  if (!repoItem) return "No repository is open."
  if (!amend && String(message).trim() === "") return "Enter a commit message."
  if (!amend && repoItem.staged === 0) return "Nothing is staged. Stage some changes first."
  if (String(message).length > MAX_MESSAGE) return "The message is too long."
  return ""
}

/// The files of a repository in the groups of the Changes list, each with its rows; a group with none is left out.
function groupedFiles(repoItem) {
  if (!repoItem) return []
  var out = []
  for (var i = 0; i < GROUPS.length; i++) {
    var rows = repoItem.files.filter(function (file) { return file.group === GROUPS[i].key })
    if (rows.length) out.push({ key: GROUPS[i].key, label: GROUPS[i].label, rows: rows })
  }
  return out
}

/// A string as GVariant text: JSON's own escapes are GVariant's. A character GVariant cannot hold (NUL, a lone surrogate) is dropped.
function gv(value) {
  var source = String(value)
  var out = ""
  for (var i = 0; i < source.length; i++) {
    var unit = source.charCodeAt(i)
    if (unit === 0) continue
    if (unit >= 0xd800 && unit <= 0xdbff) {
      var next = source.charCodeAt(i + 1)
      if (next >= 0xdc00 && next <= 0xdfff) {
        out += source[i] + source[i + 1]
        i++
      }
      continue
    }
    if (unit >= 0xdc00 && unit <= 0xdfff) continue
    out += source[i]
  }
  return JSON.stringify(out)
}

function action(name, parameter) {
  var argv = ["gapplication", "action", APP, name]
  if (parameter !== undefined) argv.push(parameter)
  return argv
}

function stageArgs(repoPath, file, stage) { return action("repo-stage", "(" + gv(repoPath) + ", " + gv(file) + ", " + (stage ? "true" : "false") + ")") }
function commitArgs(repoPath, message, amend) {
  return action("repo-commit", "(" + gv(repoPath) + ", " + gv(String(message).slice(0, MAX_MESSAGE)) + ", " + (amend ? "true" : "false") + ")")
}
function threadArgs(id, mute) { return action("thread-done", "(" + gv(id) + ", " + (mute ? "true" : "false") + ")") }
// What a click asks the app to show: a kind and a value, as one line the app splits at the first bar.
function noticeArgs(kind, value) { return action("notice", gv(kind + "|" + value)) }
function plainArgs(name) { return action(name) }

/// What a click on an activity asks the app to show, or null when there is nothing safe to ask for: a stopped operation shows the
/// changes, a push the graph, a pull request its page only when the address is an https one.
function activityArgs(item) {
  if (!item) return null
  if (item.kind === "operation" && item.repoPath) return noticeArgs("changes", item.repoPath)
  if (item.kind === "push" && item.repoPath) return noticeArgs("graph", item.repoPath)
  var url = item.body && typeof item.body.url === "string" ? item.body.url : ""
  if (url.indexOf("https://") === 0 && url.length <= 500) return noticeArgs("pull", url)
  return null
}
function startArgs() { return ["gapplication", "launch", APP] }

var exported = {
  parseFeed: parseFeed, isLive: isLive, barState: barState, tooltip: tooltip, ago: ago, pickRepo: pickRepo, badge: badge,
  checksWords: checksWords, checksIcon: checksIcon, reviewWords: reviewWords, reasonWords: reasonWords, pullTips: pullTips, threadTips: threadTips, activityTips: activityTips,
  statusLine: statusLine, commitReason: commitReason, groupedFiles: groupedFiles, gv: gv, stageArgs: stageArgs,
  commitArgs: commitArgs, threadArgs: threadArgs, noticeArgs: noticeArgs, plainArgs: plainArgs, startArgs: startArgs, activityArgs: activityArgs,
  TABS: TABS, GROUPS: GROUPS, STALE_MS: STALE_MS, CAPS: CAPS
}
if (typeof module !== "undefined") module.exports = exported
