# Plan: Git Atlas for macOS

Status: the mock-up (design/mockup, 16 boards) was approved on 2026-12-16 and spike 0 has run. Milestone 1 (`GitAtlasKit/Core`)
milestone 2 (the window: Graph and Changes, in Liquid Glass), milestone 3 (pull requests and the inbox, checked against a local stand-in
server, not yet against real GitHub), milestone 4 (the notch, on the artificial notch of this docked Mac) and milestone 5
(activities and notifications; the system Live Activity is left for milestone 6, see below) are built, see Milestones 1 to 5 below. Writing commit messages with Copilot, like the extension,
is parked until the product is final, on the Copilot command line tool (Decisions 10). Spike 0 has open items that need him (see Spike 0). The research
behind every statement, including the spike results, is in `design/research/RESEARCH.md`.

## What it is

One native app for macOS 27.3 that joins two VS Code extensions:

- **Git Atlas**: the git graph, branches, working changes, rebase and merge state.
- **PR Overview**: pull requests, review state, checks and the GitHub inbox.

It shows them in four places that read one model: the notch, Live Activities, widgets and notifications, and a
window. The window has Pull requests, Inbox, Graph and Settings. PR Overview gets a new UI that follows Git Atlas:
a status line first, a table in the middle, CI as its own column, an inspector instead of a hover card.

## Principles

- Practical, not decorative. Dark first, the Git Atlas lane colours, the same table everywhere.
- The status line says what is wrong before the table says what exists.
- Nothing destructive behind one key or one banner button. Discard, Abort and Merge ask first.
- One model, several views. The notch, the window and the widgets never keep separate copies of a fact.
- Do not claim what is not measured. The notch is a custom window; the system Live Activity is seen in the menu
  bar of a display without a notch and not yet on a notch MacBook.

## Architecture

```
GitAtlas.app            not sandboxed: runs git, watches folders, talks to GitHub
  Notch/                panel controller, hover and click, compact and open states
  Window/               Pull requests, Inbox, Graph, Settings (SwiftUI)
  MenuBar/              MenuBarExtra, the fallback on displays without a notch
  Activities/           activity manager: notch first, ActivityKit optional
  Notifications/        engine and rules
  Snapshot/             writes the widget snapshot into the app group
GitAtlasWidgets.appex   sandboxed: widgets, controls, ActivityConfiguration
GitAtlasKit             Swift package shared by both
  Core/                 git runner, parsers, graph layout, models, attention, news
  GitHub/               GraphQL and REST client, auth, polling with ETag
  Views/                SwiftUI views used in the notch, the window and the widgets
```

Rules that follow from the research:

- The app is not sandboxed because it must run `git`, watch arbitrary folders and read the user's git config. The
  widget extension is sandboxed (Apple's own extensions are) and only reads a JSON snapshot from the app group.
- The activity views live in `GitAtlasKit/Views` so the notch panel and the system Live Activity draw the same
  SwiftUI. The setting "Show activities in: Notch, Menu bar, Both" picks the host.
- ActivityKit, measured in spike 0: a request needs a visible window or panel (the notch panel counts) and an
  installed, registered copy of the app, so dev builds get an install step. The extension needs the sandbox
  entitlement. Activities outlive the process, so the app ends or adopts them on launch (five per app at most).
- The widget snapshot goes through an app group named with the team prefix (`<TEAM>.dev...`), not `group.*`. The
  non sandboxed app writes, the sandboxed extension reads. Measured on the personal team, needs no profile.
- Display changes: the notification fires several times per change and the main display can flip for about 2 s while
  displays come back (measured). Coalesce, move the notch UI only after about 2.5 s without a change (a proposal from
  that 2 s), and read `safeAreaInsets`, the menu bar height and the frame afresh every time: the notch is 38 pt or 32 pt
  by scaled mode and external modes change with the lid. The panel is moved with `setFrame`, never recreated.
- The git watcher ignores `.git/objects` and `*.lock`, debounces about 200 ms and reads with `GIT_OPTIONAL_LOCKS=0`.
- Tokens live in the Keychain. No telemetry. No file under the user's home holds a secret.
- File names follow the house standard: small, kebab-case, about 150 lines, hard stop at 200. Swift does not care
  about file names, so this costs nothing. Comments only where the code is not self-evident.

### What is ported from the extensions

| Swift | Source |
| --- | --- |
| Git runner, log arguments | `git-atlas/src/host/git/git-runner.ts`, `core/git/log-args.ts` |
| Parsers: log, status, refs, stash, track | `git-atlas/src/core/git/parse-*.ts` |
| Operation state, rebase progress | `host/git/read-operation.ts`, `read-rebase-progress.ts` |
| Graph lanes and rows | `git-atlas/src/core/graph/layout.ts`, `rows.ts`, `badges.ts` |
| PR state, attention, news | `pr-overview/src/core/format/pr-state.ts`, `core/model/attention.ts`, `news.ts` |
| Queries, mapper, notifications | `pr-overview/src/core/github/search-queries.ts`, `pull-request-mapper.ts`, `notifications.ts` |
| Host rules (github.com, GHE.com, Server) | `pr-overview/src/core/github/endpoints.ts` |

New in the app, with no TypeScript original: merged detection, per check detail, branch checks without a pull
request, the activity state machine, the notch window, the widget snapshot.

## Activities

| Activity | Starts when | Ends when | Detected by |
| --- | --- | --- | --- |
| Operation stopped | rebase, merge, cherry-pick or revert stops with a conflict | no file unmerged and the operation finished | `.git/rebase-merge`, `MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD`, `status --porcelain=v2` |
| Push | a push starts (own: `--progress`; other: process list) | the push exits | process and exit status |
| Checks | GitHub reports check runs for the pushed branch or an open pull request of yours | the last check ends | polling, 10 s while active |
| Merged | an open pull request disappears and a lookup says MERGED | 6 s | GitHub state lookup |
| Review requested | a new item in the review-requested search | 6 s | polling |

At most two compact activities are shown (one on each flank), the urgent one on the left. The activity state is
derived from git and GitHub on every start, so it survives a restart of the app.

## Notifications

Five events: conflict (time sensitive), review requested, checks failed, merged, push finished (only for pushes
started in the app). Grouped by repository. Open actions only. Skipped when the same thing is already in front of
the user. GitHub has no push channel for this app, so three of the five are polled and can lag by the interval.

## Milestones

Each milestone ends with something that runs, a verification written down, and Anørak's word before the next
one starts.

| # | Milestone | Done when |
| --- | --- | --- |
| 0 | Spike, no product code | A scratch app on this Mac proves or rules out each item in the list below. The results are written into RESEARCH.md and PLAN.md is corrected. |
| 1 | Core | `GitAtlasKit/Core` reads a repository: graph rows, status, operation state. Tests run against fixture repositories created in a temporary folder. The rows equal what the extension shows for the same repository. |
| 2 | Window: Graph and Changes | The Graph board, read only, then staging and commit. |
| 3 | Window: Pull requests and Inbox | Sign in, the table, the inspector, the inbox, per check detail. The PR boards. |
| 4 | Notch | Rest, compact, open with the four tabs, on the real notch. Menu bar fallback. |
| 5 | Activities and notifications | The five activities in the notch, the five notifications, the Notch, Menu bar, Both setting. The system Live Activity behind "Menu bar" needs the widget extension, so it is built with milestone 6. |
| 6 | Widgets and controls | The widget extension, with the system Live Activity (the "Menu bar" and "Both" choices) first, then the snapshot, the widgets of the boards in both renderings, controls last. |
| 6b | Parity with the extension | What Anørak's first try found missing: the diff of a file, hover cards and context menus, the branch, tag, stash and remote actions, fetch, pull and push, the side panel and view and search options, reflog undo, branch health, and a richer pull request view. Written after milestone 6, in his order, one step at a time (see "Milestone 6b"): steps A (diff panel), B (menus and actions) and C (toolbar, side panel, search, view options, compare, reflog, branch health, pins) are built; D is the pull request depth, and E (his word) is interactive rebase, where did this go, release notes, move a branch here and dragging in the graph. |
| 7 | Settings, login item, polish | The Settings board, launch at login, keyboard and VoiceOver pass. (Light appearance came earlier, in the milestone 3 revision round.) |
| 8 | Copilot commit messages | The extension's button, prompt, consent and settings, through the Copilot command line tool. Parked by Anørak until the product is final. |

### Milestone 1: done, verified 2026-12-16

`GitAtlasKit` is a Swift package (swift-tools-version 6.2, macOS 27.0, Swift Testing) with the extension's read side ported
file for file: the git runner, the parsers (log, refs, stash, status, numstat), the lane layout, the badges, the rows,
and the readers for refs, status, operation state, rebase progress and the fetch time. No dependency besides Foundation and CryptoKit.

- **Models** are `Codable, Equatable, Sendable` and use the extension's JSON field names, so the extension's output decodes into
  them and compares with `==`. That is what the parity tests rely on.
- **Access** was internal, tests use `@testable import`. It became `public` in milestone 2, when the app target needed it.
- **Tests (35 run by default, plus the opt-in real repository one)**: parser and layout cases ported from the extension's own tests; the readers on fixture repositories built in a
  temporary folder with fixed names and dates; the busy repository (branches, a merge, tags, a remote ahead and behind, a stash,
  a dirty tree) and a stop in each of merge, rebase, cherry-pick and revert; an unborn repository and a detached HEAD.
- **Parity**: `tools/dump-core.mts` runs the extension's own `readGraph` and `readStatus` on a repository and prints JSON; the
  Swift tests decode it and compare every row, the lane count, paging, head, and the whole status. Five filter variants on the
  busy repository, every operation, unborn and detached all match. The tests are skipped, saying why, where node or the
  extension is missing.
- **Parity on real repositories**, opt in with `GIT_ATLAS_PARITY_REPO=<path> swift test --filter RealRepositoryParityTests`:
  1,000 rows each on two large repositories (one with 27 merges in those rows, one with 611 refs), default and first parent, equal to the
  extension, repositories unchanged afterwards (status and index timestamp checked).
- **The parity tests can fail**: with the lane colour logic broken on purpose they reported the differing rows, then passed again
  after restoring the file.

What is not covered: a repository with a rebase stopped on an edit or a failed pick (the reason `edit` and `failed`), submodules,
a worktree, and a very large history (the whole comparison of one real repository took about 1.3 s, node start included).

### Milestone 2: built and verified 2026-12-16

The window, in `App/`: the Graph view read only, then staging, unstaging and commit in the Changes view. `GitAtlasKit` gained
what the window needs, and the app is built in Liquid Glass (decision 8).

**Kit**
- Access is now `public`.
- `readCommit` (message, parents, files) and `CommitView`. Every commit of the busy fixture equals the extension's `readCommit`.
- Write actions in `Core/Write`: `stage`, `unstage`, `unstageAll`, `commit` and amend. An empty message or nothing staged
  is refused with a message. A failing hook keeps its output: `GitError.message` is the first line, as in the extension, and
  `GitError.output` is the whole report.
- `RepoWatcher` (FSEvents): the work tree plus the `.git` state names from spike 0, no `.git/objects`, no `*.lock`, no hooks
  or logs, a 200 ms trailing debounce, reads with `GIT_OPTIONAL_LOCKS=0`. Watcher paths go through `realpath`, because
  Foundation's `resolvingSymlinksInPath` drops `/private` while FSEvents keeps it (a test found that).
- `LaneGeometry` and `LaneCell` draw the lanes, a port of the extension's geometry.
- 61 tests in 13 suites, plus the opt-in real repository one.

**App** (`App/GitAtlas.xcodeproj`, generated by `tools/gen-xcodeproj.py`, folder-synchronised so new files need no project edit)
- Not sandboxed, Apple Development signing, deployment target 27.0. The team is passed on the command line and stored nowhere:
  `xcodebuild -project App/GitAtlas.xcodeproj -scheme GitAtlas -configuration Debug DEVELOPMENT_TEAM=<team id> build`.
- `AppModel` holds the open repositories (remembered in user defaults), the selected one and the view. `RepoModel` holds one
  repository: graph, status, refs, filter, selection, the commit box. One read at a time; a change that arrives during a read
  asks for one more. The head commit is selected until something else is.
- Debug builds read launch options from the environment: `GITATLAS_REPOS` (colon separated paths, not remembered),
  `GITATLAS_NOW` (a fixed clock, for dates), `GITATLAS_SECTION=changes`, `GITATLAS_SELECT=<hash prefix>`, `GITATLAS_WIDTH=<points>`.
- `tools/make-harbor-fixture.mts <folder>` builds the mock-up's invented repositories (harbor-api with the board's 25 commits and
  six working changes, plus three small ones) so the window can be compared with the boards.

**Scope I chose, and what is left out**
- Sidebar: Repositories and Git (Graph, Changes). No Pull requests or Inbox (milestone 3), no Branches, Tags, Stashes.
- Toolbar: a Branches menu and search. No Fetch, Pull or Push (not read only), no author or date filter (the extension has none).
- Status line without PR and checks segments, details without a Pull request row, no Discard or Stash.
- A commit hook's output is not streamed live: a spinner, then the output if it fails.
- Avatars are initials on a hashed colour, no Gravatar fetch. Dark appearance only; light comes with milestone 7.
- The Changes view has no board of its own. It follows the notch Changes board (groups, message, "Commit N staged", Amend,
  "Committing to <branch>") with a Conflicts group, and an operation note instead of the commit box during a merge or rebase.

**Checked** (invented repositories from the fixture script, copies of them for everything that writes)
- Build succeeds, signed. 61 Kit tests pass.
- Graph and Changes rendered at the board's size and compared with the board before the glass change: lanes, badges,
  avatars, dates, columns, the WIP row and the status line match. Differences: ahead count (the invented topology cannot give
  the board's ↑2), file order in the details (git's order), hashes.
- In the real window after the glass change, driven through the accessibility tree: a fresh launch selects the head commit;
  Stage all; a commit refused by a failing pre-commit hook (hook output shown under the card, message kept, HEAD and index
  unchanged); the same commit after removing the hook (subject, body and five files correct in git, graph shows it at the top
  without a click, count and badge drop); Amend prefills the old message, and amending with one more staged file rewrites
  HEAD without adding a commit; an edit made outside the app shows up in the window by itself (watcher); search filters the
  rows; Down moves the selection and the inspector follows; clicking an already selected sidebar row keeps both highlights;
  the status capsule at the default width and at the minimum width of 1100.
- Not clicked through: Unstage all and the hover buttons (the Kit tests cover unstaging), the Branches menu (a toolbar
  menu cannot be opened from the background), Remove from Git Atlas (context menu), the Open Repository panel, the
  operation note during a real merge or rebase, light appearance, VoiceOver, a repository with thousands of commits in the window.
- Two things found and fixed while checking: the sidebar dropped one highlight when an already selected row was clicked again,
  and a long branch badge pushed the author, hash and date columns out of line at a narrow width.

### Milestone 3: built 2026-12-16, checked against a local stand-in (not yet against real GitHub)

Sign in, the Pull requests table with its inspector, the Inbox, and per check detail, in Liquid Glass like milestone 2.

**Kit (`GitAtlasKit/GitHub`)**: the PR Overview extension's data side, ported file for file: endpoints (github.com,
`<tenant>.ghe.com`, Enterprise Server), the search queries, the mapper, the sections and filters, the attention counts, the
notification mapper and reasons, the remote parser and repository patterns, ages. A GraphQL and REST client with the
extension's rules: bearer token, three attempts with a 1 s and 2 s backoff, rate limit and secondary limit waits (60 s, capped at 30 s
per wait), a SAML error of its own, ETag and the poll interval on notifications. Added beyond the extension: the per check detail
query (`fetchPullRequestDetail`: reviewers, files and lines, each check with status and duration), merged and closed
detection for `state_change` threads, `muteNotificationThread`, `markAllNotificationsRead`, and `checkToken` (GET /user, login, scopes, expiry).

**Sign in**: the app asks for a dedicated token (decision 2026-12-16; device flow is parked), keeps it in the Keychain (service
`Git Atlas`, one item per host) and checks it with GET /user. A rejected token signs out; a token without the `repo` scope gets
a warning in the account menu, which also shows the expiry the host reports. The sheet links to the host's new token page with
`repo` and `read:org` preselected. Both of Anørak's tokens (github.com, and the company tenant) answered 200 on `/user`,
`/notifications` and GraphQL with a 60 s poll interval and no `x-github-sso` header; the tenant's token reports an expiry header.

**App**: the sidebar gets Pull requests (Needs you, Mine, Drafts, All open, with counts) and Inbox (Unread with a badge, All
notifications). The table has pinned group headers, sortable columns, glass filter menus (repository, author, state, checks),
a Needs attention toggle and search. The inspector shows reason, branch, review, changes and each check, with Open on GitHub,
Show in Graph (for a repository that is open in the app and whose remote matches) and Copy link. The inbox has the Unread, All and
Participating tabs, a Reason and a Repository filter, the unread dot, Done, Mute and Mark all done. Polling: pull requests every
5 minutes, the inbox on its own poll interval (at least 60 s) with ETag, the selected detail every poll.

**Scope I chose, and what is left out**
- The search is unscoped (everything the signed in user is involved in). The extension's repository and organisation scope,
  its exclude patterns, its settings and its news toasts are not ported (the toasts belong to milestone 5).
- Participating is "reason is not subscribed", an approximation of GitHub's own filter.
- No Checkout button (the board has one): it needs a local clone and a write action, so it waits for a decision.
- Sidebar repository rows keep the change counts of milestone 2, not the board's pull request counts.
- "Mark all done" sends one DELETE per thread, concurrently, with a rollback of the ones that fail.
- The board's status line says "3 need you" next to a sidebar badge of 4. The app counts review requests plus my pull requests
  needing attention in both places (the extension's `needsYou`).

**Checked**
- 102 Kit tests in 19 suites pass (41 new). 10 parity tests run the extension's own code on one invented data set
  (`tools/github-board.mts`, `tools/dump-github.mts`) and compare pull requests, sections, attention, filters, endpoints,
  remote parsing, patterns, labels and ages. A deliberate break of the conflicting-state rule was first not caught, because no
  fixture pull request had only that problem; I added one, the break was then caught (7 issues reported) and the file restored.
- The client tests cover retries, rate limits, SAML, ETag and paging; the fetch, poll and detail tests use a stub transport;
  a Keychain round trip passes.
- In the real window against `tools/mock-github.mts` (a stand-in server on 127.0.0.1 that accepts the made-up token
  `mock-token` and serves the invented board data): sign in typed by Anørak, then Needs you 4, Mine 3, Drafts 1, All open 7
  with the board's groups, review and check columns; the inspector with the five checks of the board's pull request;
  sorting by title; Show in Graph opening the right repository with both highlights right; the inbox with the Merged pill
  (resolved from the pull request detail), Done, Mute (subscription ignored, then DELETE) and Mark all done as the request
  log shows, then "Nothing unread"; a restart restores the session from the Keychain and the Unread tab; the status line at a
  narrow width. Debug options: `GITATLAS_PLACE=pulls|mine|drafts|all-open|inbox|inbox-all` and `GITATLAS_GITHUB_BASE=<url>`
  (the Keychain item then belongs to a separate stand-in service).
- Not checked: real GitHub (only Anørak can type a real token; the first run against a real account may show data shapes the
  invented data does not), typing in the toolbar search field (it cannot be typed into from the background; filtering is covered
  by the parity tests), the account menu and sign out (a toolbar menu cannot be opened from the background), the Reason and
  Repository menus, light appearance, VoiceOver, an account with thousands of pull requests or notifications.

### Milestone 5: built 2026-12-16, checked on the artificial notch and a local stand-in

**What exists.**

- **Kit (`GitAtlasKit/Core/Activity`, `Core/Write/operation-actions.swift`).**
  - Activity models for the five kinds, derived from what is there rather than stored: an operation stopped in a repository
    (from `status`), a push (from the process list), checks running on a pull request of yours (from the search result),
    and the two short ones, merged and review requested.
  - `compactPair` picks the two for the flanks, the urgent one on the left.
  - `parsePushProcesses` reads `ps` output: only the `git` program itself with `push` counts (also `git -C <path> push`), not
    `git-remote-https` or `ssh`.
  - Trackers turn changes into events once: `PullTracker` (new review request, checks turning failing, a pull request that left
    the open list), `OperationTracker` (an operation that stops with files in conflict), `PushTracker` (a push that left the
    process list). The first load only remembers, so a restart announces nothing old.
  - `notificationPlan` gives each of the five events its text, level (time sensitive, active, passive), thread (one stack per
    repository) and Open actions; `shouldPresent` skips a notice when the window is in front or the notch is open on the view that
    shows it.
  - `continueOperation` and `abortOperation` for the four operation kinds, with the editor turned off; continue is refused while a
    file is unmerged.
- **App.**
  - `ActivityCenter` (the list is a computed property over the repositories, the process list and GitHub, so nothing can go
    stale); polls the process list every 2 s and, while checks run or for two minutes after a push ended, the pull requests and
    the checks every 10 s.
  - The notch: the resting flanks (activity symbol and count on each side; with one activity the symbol is left and the count
    right; with none, the attention badge as before), an activity strip above the tabs with one line per activity, and a card per
    activity (operation with progress segments, files and Open in VS Code, Show in graph, Continue, Abort; checks with a row per
    check; push; merged and review requested). A new operation, merged or review request opens the notch on its card by
    itself (4 s for an operation, 6 s for the others) and folds back. A click on a notch that shows a stopped operation opens the
    Changes tab of that repository.
  - `NotificationEngine` (UserNotifications): grouped by repository, three categories with Open actions only, a tap or button
    routed back through `AppModel.open(_:)`.
  - The setting "Show activities in: Notch, Menu bar, Both" and "Send notifications" in the Notch pane of Settings. The default is
    Notch, as on the Settings board. With "Menu bar" the notch stops drawing activities.
  - The menu bar item label shows the most urgent activity (its symbol and count) in place of the branch glyph, so a Mac whose
    notch is not drawn still sees it.

**Checked.**

- Kit: 148 tests in 28 suites pass (19 are new). Continue and abort run against real repositories for all four operation kinds; the
  tests for the parser, the trackers, the plans and the skip rule can fail (I broke the skip rule on purpose and the test said so).
- Live, on a scratch repository and the stand-in server (new `/__mock/add-review`, `/__mock/fail-checks`, `/__mock/merge`):
  - A `git rebase main` run outside the app stopped on two files: the notch opened by itself on the card (title, step 1 of 2, branch
    onto main, progress segments, the two files, the four buttons), Back folded it, the resting notch showed the operation on the
    left with 2 and the checks on the right with 2/5, and a click opened the Changes tab with the conflicts first.
  - Abort asked first with the explanation; Cancel left the rebase stopped; Abort put the repository back on its branch with its
    original history.
  - A slow `git push` from a terminal showed as "Pushing", mapped to the right repository from its working directory, and ended with it.
  - A new review request and a merged pull request each opened their card; failing checks ended the checks activity.
  - Setting "Menu bar" took the activities off the resting notch.
  - The right flank padding the user asked for: 14 pt from the curved edge on both flanks, measured on a screenshot.

**Not checked.**

- **Notification delivery.** The first run asks for the notification permission; the prompt is the user's to answer, and nothing was
  delivered or seen. The engine, the rules and the routing code are built and the rules are tested, but no banner was observed.
- The system Live Activity (the board's "Menu bar" meaning), the hardware notch, a second display, and the menu bar item's label (the
  code is three lines; the tool could not click or read the menu bar there).
- A push finished notification: the app has no Push button, and the plan sends that notice only for pushes started in the app, so
  nothing triggers it today. Pushes from a terminal are shown as an activity only.
- Real GitHub: the checks and the merged lookup follow the same shapes as the stand-in data.

**Deviations from the boards.**

- The checks poll is 10 s while one runs and after a push, but the baseline stays 5 minutes for the pull requests, not 60 s (fewer
  GitHub calls); a push from a terminal starts the fast poll, so the checks are still caught.
- The compact flanks show at most two activities; a third is only in the strip and the card.
- The conflict card does not say "both modified, 2 hunks" per file, only "in conflict": git's status gives the paths. The push card
  has no commit list or percentage (git prints progress only to the process that started the push, and this one started elsewhere).
- Show in graph and Open on GitHub on a toast open the app's own views; the toast cards have no Mark as done.
- A check that runs for hours shows as `485m 7s`, as the inspector already does.

**Open items.**

- Time-sensitive (added on Anørak's word, 2026-12-16): `App/GitAtlas.entitlements` holds
  `com.apple.developer.usernotifications.time-sensitive`, and the project generator points the app at it. Building with
  `-allowProvisioningUpdates` let Xcode register the app's identifier on the personal team and make a profile (valid a year). The built
  app carries the entitlement and the profile allows it; the app launches with it. Delivery of a time sensitive banner is still unseen.
  A build now needs `-allowProvisioningUpdates` the first time on a team. The Keychain token item was made by builds without the
  identifier entitlement, so macOS may ask once whether the app may use it.
- A Push button in the window would give the push finished notice a trigger.
- The system Live Activity: with the widget extension in milestone 6.

### Milestone 4: built 2026-12-16, checked on the artificial notch (not yet on the hardware notch)

Placement, rest, open with the four tabs, the menu bar item and its fallback, the Notch pane of Settings, tooltips and right click
menus. Compact activities and notifications came with milestone 5.

- **Kit**: `GitAtlasKit/Core/Notch` decides where the UI goes. `notchGeometry` reads a display (safe area top, the two auxiliary
  widths, the menu bar height): a hardware notch is its measured width and height, an artificial one is 220 pt wide and as high
  as the menu bar (32 pt when it is hidden). `notchFrame` grows that zone sideways and down from the top centre. 7 tests, which
  include the numbers measured in spike 0. The whole package was 129 tests in 24 suites at milestone 4 and is 148 tests in 28 suites at milestone 5, all passing.
- **Panel** (`App/GitAtlas/Notch`): a borderless, non activating panel above the menu bar, drawn with the board's shape (ear 9,
  radius 24 open; 6 and 15 compact). Rest on a hardware notch draws nothing. Rest on an artificial one is the 220 pt notch with a
  50 pt flank, a red dot and the attention count. Open is 680 by 380, or 800 by 600 with the graph extended. Hover opens it after
  a delay (300 ms, a setting), a click pins it, Esc and a click elsewhere close it, and leaving an unpinned panel closes it after
  400 ms. The panel never takes the active app away, and becomes the key window only when it is clicked.
- **Display changes**: the panel is placed on `NSScreen.screens.first` (the main display) and again after the displays have been
  quiet for 2.5 s, because one change fires several notifications and the main display flickers for about 2 s (spike 0).
  The geometry is read afresh every time, never cached.
- **Tabs** are the app's own models, not copies: Graph (the window's rows with fewer columns, selection, Show more, the
  uncommitted row opens Changes), Changes (a list of the groups on the left, stage and unstage on every row, a commit column on
  the right with the message, amend and Commit), Pull requests (Waiting for my review and My pull requests, with checks and
  avatars), Inbox (unread threads with Done). Double click or Enter opens the item in the window.
- **Extended graph**: the first lane sits exactly under the camera, age and badges to its left, initials and subject to its
  right. The button in the header toggles it and the choice is remembered.
- **Tooltips and right click** (his request): every header button, tab, row and the Stage and Commit buttons have a tooltip.
  Pull requests and threads have the window's menus (Open on GitHub, Show in Graph, Copy Link, Copy Reference; Open on GitHub,
  Done, Mute, Copy Link). Files offer Stage or Unstage, Show in Window and Copy Path. Commits offer Open in Window, Copy Commit
  Hash and Copy Subject. A right click pins the panel like a left click does, so a menu does not vanish with it.
- **Commit box** (his feedback on the first Changes tab): the Changes tab was rebuilt as two columns with the same left edge as the
  header and tabs, a status line that says how the changes divide, a column heading, and one message editor shared with the
  window (`CommitMessageField`), so the placeholder is at the same place as the first typed character. I checked that by typing
  the placeholder's own text into both boxes and comparing the pictures.
- **Menu bar item**: a branch glyph and the attention count, with the same content as the notch in a popover (660 by 420). The
  Settings pane has Show Git Atlas in the menu bar and Hide it until something needs me.
- **Settings, Notch pane**: Display (main display), If the main display has no notch (Draw one, Menu bar item only), Open
  (On hover, On click), Hover delay. Menu bar item only removes a drawn notch and never a hardware one.

**Checked on this Mac** (lid closed, so the main display is the 3440 by 1440 external one and the notch is the artificial one),
against the stand-in server and a copy of a test repository:
- Rest at 270 by 30 with the dot and the count; open at 680 by 380 centred on the display; all four tabs with real rows; the
  extended graph; the Changes tab with staged, changed and untracked files.
- Stage all, typing a message and committing from the notch, and the commit appearing in the window's graph.
- Esc, outside click, pinned and unpinned leaving, and hover opening (the log showed an unpinned exit closing 408 ms later),
  all by Anørak's own use and by my trace.
- Settings: Menu bar item only removed the drawn notch and Draw one brought it back. The pane fits its window.
- The menu bar label appears and disappears with the app. Open Git Atlas on the notch brings the window back after it was closed.

**Not checked**: the hardware notch (the lid was closed), the second display and plugging in or out inside the app (spike 0
covered the panel, not this code), On click mode and the hover delay slider, the popover opened from the menu bar item (an
overlay window of Magnet sat on the menu bar and my click tool refused to click through it), whether a tooltip shows
in the panel, a right click menu in the panel (my tools cannot open one), light appearance (the notch is always dark),
VoiceOver beyond the labels, Stage Manager and mirrored displays.

**One thing I could not explain**: in one run the app quit by itself some seconds after I closed its only window with the
notch open. I could not reproduce it in three more tries, and no crash report exists.

**Deviations from the boards**: one height (380) for every tab, where the boards use 380, 366 and 352; no Fetch, Pull or Push
buttons, because the app has no such actions yet; no pull request or checks line in the notch status line; no search or filter
icons in the header; the header chip is the repository picker with the branch; the Changes tab is a list and a commit column
where the board has the commit box at the right of a tree.

### Milestone 6: built 2026-12-16, checked in the real window and as renders (not yet in the system's widget gallery)

- **Kit**: `Core/Snapshot` holds the one thing the app writes and the extension reads: `WidgetSnapshot` (signed in, the needs
  counts, pull requests, inbox threads, repositories with their branch, changes, head, operation, a few graph rows, checks),
  `makeSnapshot` (caps: 8 pull requests, 6 threads, 8 graph rows, 3 checks), `SharedStore` (the app group folder) and `QuietState`
  (`quiet.json`, for the Quiet control). `Core/Activity/live-activity-state.swift` turns an activity into the Live Activity's
  state. The widget views live in `Views/Widgets`, so the extension, the tests and the debug renderer draw the same thing.
  `Core/Write/fetch-actions.swift` is `git fetch --all --prune` without a prompt.
- **Extension** (`App/GitAtlasWidgets`, sandboxed, `dev.gitatlas.GitAtlas.widgets`): seven widgets (Branch small and medium,
  Needs you small, Pull requests medium, Checks small and medium, Rebase small, Inbox medium, Graph large), three controls (Fetch
  all, Pull requests with its count, Quiet for an hour) and the Live Activity. The widgets read the snapshot and open the app through
  `gitatlas://` links. The app group is the team-prefixed one, because the `group.` style did not reach the profile (spike 0).
- **Snapshot writer** (`App/GitAtlas/Snapshot`): writes after a 2 s debounce when the content changed or the file is over 5 minutes
  old, and reloads the widget timelines only when the content changed. Timelines refresh every 20 minutes. A repository that is not
  the open one gets a small graph read, cached while its status does not change.
- **Live Activity** (`Activities/live-activity-host.swift`): the "Menu bar" and "Both" settings start up to the first two activities
  of the center as system Live Activities (ActivityKit, macOS 27.3; the app and the extension keep a 27.0 target and check
  availability); "Notch" ends them. The Quiet control holds back notices and arrivals while it is on.
- **Links**: `gitatlas://pulls`, `inbox`, `pull?url=`, `changes?path=`, `graph?path=`, `editor?path=`, `fetch-all`. A path must be an
  open repository and a pull request URL must be http or https; anything else is ignored. A link reuses the one window (the
  window group is told not to open a new window for an external event).
- **Checked**: the Kit suite (166 tests in 33 suites at the end of milestone 6b step A, 19 of them for the snapshot, the quiet state
  and fetch); the nine widget views rendered dark and light from a real snapshot and compared with the boards (light mode on the
  pull requests and the branch); the snapshot written into the app group and read back by the app (2 repositories, 7 pull requests,
  4 threads, 1 check); on an installed copy with "Menu bar" two pills appeared left of the status items and "Notch" ended them; links
  `pulls`, `graph` with a valid path (window retitled, still one window), a path outside the open repositories and a `file:` URL
  (both ignored).
- **Not checked**: the widgets in the system gallery and on the desktop, the accented and the monochrome rendering (the renderer
  cannot force them), the controls in Control Center and the menu bar, the effect of the Quiet control (code and tests only), the
  links `inbox`, `changes`, `editor` and `fetch-all`, a click on a Live Activity pill and its expanded view, a notification banner,
  macOS 27.0, the hardware notch. One pill with a 7 appeared in a menu bar capture that the host's own report did not list; it was
  not identified.
- **Deviations**: the Graph widget exists only large; the widgets use the system's tertiary fill as their container background; the
  Live Activity shows the first two activities of the center, not a chosen one.

### Milestone 6b: parity with the extension (written 2026-12-16, after Anørak tried the app)

What he found, in his words reduced to the list: clicking a modified file shows no diff; there is no hover card on a branch and no
context menu; most of the extension's options are missing (remotes, tags, stashes, fetch, pull, push, the side panel with Commit,
Changes and Compare, the view options, reflog undo, branch health, the options of the search bar); and the pull request view should
carry more from GitHub, with GitHub's own rendering in a bottom central panel.

These were left out of milestone 2 (its list says the sidebar had no Branches, Tags or Stashes and the toolbar no Fetch, Pull or
Push) and then not scheduled. They are scheduled now, before milestone 7.

What the extension has, read from its source (`package.json`, `core/menu`, `core/protocol/actions.ts` and the names of the files in
`webview/render`; the bodies of the other render files are to be read before each step):

- **Commands**: focus, interactive rebase, open rebase, open in editor tab, refresh, select repository, fetch all, pull, push, undo
  last action, show reflog, branch health, working changes, compare branches, search commits, full screen, walkthrough.
- **Commit menu**: checkout (detached), create branch, create tag, merge into the current branch, rebase onto, interactive rebase onto,
  cherry-pick, revert, reset (soft, mixed, hard), where did this go, cherry-pick onto a branch, move a branch here, pin, compare with
  HEAD or with the working tree, select for compare, copy hash, copy message, open on the remote.
- **Branch, remote, tag and stash badges**: local (checkout, merge, rebase, interactive rebase, compare, release notes, rename,
  delete, copy name), remote (checkout as a local branch, merge, compare, notes, delete remote branch), tag (checkout, notes, push,
  delete), stash (apply, pop, drop). **Tools**: undo last action, reflog, branch health.
- **Webview parts**: branch and commit hover cards, refs navigation, side tabs, toolbar, view options, the search panel (modes, case,
  regex, author and path filters), compare panel and banner, dialogs (merge, move, release notes, pick, reflog, health), rebase editor
  and progress, focus bar, dragging in the graph.

The steps, in his order, each verified before the next and each with his word:

- **A. The diff of a file in a bottom panel**: built, below.
- **B. Hover cards and context menus** on the graph rows and the badges, with the write actions behind them in `GitAtlasKit/Core/Write`
  (checkout, branches, tags, merge, rebase, cherry-pick, revert, reset, stash, undo), their confirmations as in the extension, each
  tested on fixture repositories.
- **C. Side panel and toolbar**: branches, remotes, tags and stashes; fetch, pull and push; the Commit, Changes and Compare tabs; the
  view options and the search options; reflog undo and branch health.
- **D. Pull request depth**: more from GitHub (description, comments, reviews, the checks) rendered like GitHub in the bottom panel of
  step A; a pull request's files open as diffs, which needs the patch from GitHub's files endpoint.
- **E. The rest of the extension** (his word, 2026-12-16): interactive rebase (the editor and its progress view), where did this go
  (a commit's history trail), release notes for a branch or tag, move a branch here and the other dialogs, and dragging in the graph.
  After D, so before milestone 7 only if he says so.
  - **E1 to E3, built 2026-12-22: interactive rebase.** The Kit holds a port of the extension's rebase code (`Core/Rebase`: plan, autosquash, groups,
    todo, rows, summary text) with parity tests that run the extension's own code on 13 scenarios, plus the reader of the commits above a base, the
    conflict check (`git merge-tree` replay on a copy) and the runner (`git rebase -i` with the plan as todo, backup branch, autostash), tested on real
    repositories. The app has a sheet from the commit and branch menus. Stopped rebases (edit, conflict) use the existing continue and abort in
    Changes. Not seen live: dragging a row, the message popover and the P R E S F D keys (the Kit logic behind them is tested).
  - **E4, built 2026-12-22: release notes.** Kit `Core/Notes` (pull request split, Markdown, sentences, preview blocks, code spans, short names) with parity
    tests against the extension on 12 cases (`tools/dump-notes.mts`), `readNotes` tested on a real repository, a sheet from the branch, remote
    and tag menus (copy or save as `.md`). Seen live in light and dark, Markdown and preview.
  - **E5, built 2026-12-22: where did this go.** Kit `Core/Where` (story builder, git reader) with parity tests against the extension on 7 cases and
    22 relative times (`tools/dump-where.mts`) and reader tests on real repositories; a sheet from the commit menu. One deliberate difference:
    the reader lists branches by full ref name, because git 2.56 prints a remote's HEAD as just `origin` in short names, which the extension's
    filter lets through into "branches that do not". Seen live in light and dark. The extension's "cherry-pick onto a branch" button is not
    in the sheet; it belongs with the pick-onto dialog still to build.
  - **E6, built 2026-12-22: move branch, cherry-pick onto a branch, merge preview, branch drag.** Kit `Core/Move`, `Core/Pick`, `Core/Merge` (text) with
    parity tests against the extension: the wording of all three dialogs, and its own `readMovePlan` and `readPickPlan` run on one fixture
    repository (`tools/dump-plans.mts`), 8 move and 10 pick cases compared field by field; the actions (`moveBranch`, `pickOnto`) tested on real
    repositories (reflog entry, author kept, working tree untouched, refusals). The pick reuses the rebase check's `tryPick`. App: three sheets,
    two submenus in the commit menu, a button in the where sheet, and a branch label that can be dragged onto a commit (drop opens the move
    sheet). Not seen: the drag itself, the menu clicks, the confirm buttons. Differences from the extension: no live "fast-forward / moves back"
    hint under the pointer while dragging, and the cherry-pick submenu does not grey out branches that already have the commit.
  - **E7, built 2026-12-22: focus, select for compare, pin key, Settings as the board.** Kit `Core/Focus` (port of the extension's focus.ts: reachable,
    baseTip, focusSet, lane keys, the bar's words) with a parity test on 6 queries via `tools/dump-focus.mts`; `LaneCell` lights the lanes of the
    focused branch (`LaneSegment.via`) and fades the others. App: "Focus on This Branch" in the branch menus (his decision: right click, never on
    hover), the faded rows, the bar and Esc; "Select for Compare", ⌥ click and the compare line; P pins; Settings is a sidebar of panes, Notch has
    the Live Activities group with five switches (`activity.<kind>` in the defaults, read by the activity center), Accounts has Refresh
    (`pullsInterval`, `inboxInterval`; the loop ticks every 15 s), Repositories scans a folder (Kit `findRepositories`, tested). Seen live: the
    focus, the compare line and tint, the Notch, Accounts and Repositories panes. Not seen: any click, key or dialog. Not built: the board's
    "Repository: Last used or Pick for me" and the host column of the repository list.
  - **E8, built 2026-12-22: the drag hint.** Kit `Core/Focus/branch-relation.swift` (`relate`, `dragHint`, the extension's wording) with a parity test
    on every pair of commits via `tools/dump-relations.mts`. App: the drag source records the branch and its tip in the model, and the row
    under the pointer is a `DropDelegate` that shows a chip with the hint (nothing on the branch's own commit or the uncommitted row). Seen live:
    the three hints on the right rows, by a debug option; not seen: a real pointer drag.
    Removed on 2026-12-31 with the drag itself, which Linux dropped too; "Move Branch Here" in the menu of a commit stays.
  - **GitHub sign-in, built 2026-12-22.** "Authorize token for SSO…" (the link from the `x-github-sso` header, else the token list page) in Settings,
    the account menu and the pull requests note. Browser sign-in by device flow with an OAuth app client ID the person registers (Kit
    `DeviceFlow`, 7 tests; Settings, Accounts, has the field; the sign-in view shows the code). Run live against the stand-in server only. No GitHub
    App route (a GitHub App token cannot read notifications). One host signed in at a time, by his decision (2026-12-22); switching host means signing out and in.
  - **Milestone 8, built 2026-12-22: Copilot commit messages.** The Kit's `Core/Copilot` now has parity tests against the extension (prompt, patch
    split and fit, reply cleaner, left-out rules: 4 tests), the runner (`runCopilot`: the CLI with no shell, file or web tools, an empty
    working folder and a throwaway state folder, a timeout, cancellation) and the job (`prepareCommitMessage`: staged diff or amend, consent text);
    7 tests with a stand-in script. The app has the sparkle button in both commit boxes, the consent alert (Send, Send and do not ask again),
    and Settings, Git. Seen live with a stand-in tool; the real tool was called once with a made-up prompt and the same flags (exit 0, one line).
- **Decided against** (his word, 2026-12-16): hover cards in the notch. Tooltips and right click there stay (decision 9).

**Step A, the diff panel (built 2026-12-16).**

- **Kit**: `Core/Model/diff-models.swift` (`FileDiff`, `DiffHunk`, `DiffLine`, `DiffTarget`), `Core/Git/parse-diff.swift` (a unified
  diff into hunks with old and new line numbers, capped at 5,000 lines) and `Core/Read/read-diff.swift`. `readDiff` takes the two
  sides the extension's `resolveDiff` takes: a commit against its first parent (a root commit against nothing), the index against
  HEAD for a staged file, the working tree against the index for an unstaged one. Both paths of a rename are given, with rename
  detection, no text conversion and no external diff driver. An untracked file and a conflicted one are read from the working tree,
  because git has no two sided diff for them: the first is all added lines, the second shows its conflict markers. Files over 2 MB,
  files with a NUL byte in the first 8,000 and folders get a note instead of lines.
- **App**: `Diff/bottom-panel.swift` (the content with a panel under it, a drag handle, the height remembered),
  `Diff/diff-panel.swift` (a header with the status, name, origin chip (commit, Staged, Working tree, Untracked, Conflict), line
  counts, Open in VS Code, Copy path and Close on Escape; a body of hunk headers and lines in one lazy list) and
  `Model/repo-model+diff.swift`. A click on a file in the Changes list or in the commit details opens its diff. A working tree
  diff follows its file to the group it moves to after a stage or an unstage and closes when the file has no change left.
- **Tests**: 9 new (the parser: numbers, kinds, section, the no newline note, a blank context line, the cap, the notes for a binary,
  a rename, a mode change and no difference; the reader: staged against unstaged, a commit against its parent and a root commit, a
  rename, untracked, binary and missing files, conflict markers). The parser was broken on purpose and the tests failed, then it was
  restored.
- **Checked in the window** on a scratch repository: an unstaged file, a staged rename (title "from docs/old-name.md", the right
  hunk), an untracked file (2 lines), a binary file, a stage while the diff was open (it moved to the staged diff), a commit's file
  with two hunks (the row highlighted in the inspector), and light appearance. Two bugs were found and fixed: nested lists inside the
  lazy list left rows blank once the content changed (now one flat list), and the hunk header printed its section twice. The final
  build was checked through the `GITATLAS_DIFF` launch option and window captures, because the test tooling had attached to another
  running instance of the app; the clicks were made live on the build before the flat list fix.
- **Deviations**: long lines wrap, no word level highlights, no syntax colours, no staging of single hunks or lines, no compare diffs
  (step C), no diff for a pull request's files (step D), and Open in VS Code opens the file, not at a line. The first build had the
  unified view only; the panel now also has side by side (a segmented choice in its header, remembered), built from the Kit's
  `Core/Git/split-diff.swift`, which pairs the removed and added lines of a hunk.

**Findings after he built the app himself (2026-12-16), and what was done.** He saw no Gravatar or GitHub picture on branches and pull
requests, no settings or options in the notch, no Live Activity in the menu bar, and a diff that could not be shown side by side; he
asked to make sure his build matched mine, and later for long names to roll on hover. His Xcode copy matched mine in source and
signing; the difference was where it ran. The system Live Activity starts only from an app in `~/Applications`, so
`tools/install-app.sh` copies a built app there and `tools/gen-installed-scheme.py` writes a per-user scheme, "GitAtlas (installed)",
that builds, copies and runs that copy (the running copy has to be quit first). Settings now says when the app runs from somewhere
else. Avatars: a Gravatar lookup by the commit's e-mail hash, then the GitHub picture, then initials (`AvatarStore`, a lookup that
falls back quietly and is cached; a debug base url sends it to the stand-in). The notch got a gear menu with the same options as the
window (`NotchOptionsMenu`). Long names roll on hover (`MarqueeText`) in the graph badge, the sidebar and the notch chip.

**Step B, hover cards and context menus (built 2026-12-16).**

- **Kit, write side** (`Core/Write`): `ref-actions` (checkout of a branch, a remote branch as a tracking local one, a tag or a commit,
  create, rename and delete branches, create and delete tags, push a tag, delete a remote branch), `history-actions` (merge with a
  fast forward or a merge commit, rebase, cherry-pick, revert, reset soft, mixed or hard), `stash-actions` (apply, pop, drop),
  `confirmations` (the wording and the cases that ask, as in the extension) and `action-support` (the common refusals and the
  in-progress operation messages). The reflog is read in `Core/Read/read-reflog.swift` and `Core/Git/plan-undo.swift` decides what undoing the
  last action would do, with the extension's own rules (a stash moves nothing, so there is nothing to undo after it).
- **Kit, read side for the cards**: `Core/Read/read-cards.swift` (the commit card: the commit, its files, the branches and tags that
  contain it; the branch card: ahead and behind, gone upstream, activity buckets) and `Core/Read/remote-url.swift` (the web address of
  a commit, a port of `core/format/remote-url.ts`, preferring origin).
- **App**: `Support/prompts.swift` (confirm, name and choice prompts), `Model/repo-model+refs.swift` (the actions as model methods
  that report through the status line), `Graph/commit-menu.swift` and `Graph/badge-menu.swift` (the right-click menus, also used by the
  rows of the notch's Graph tab), `Support/hover-card.swift` and `Graph/commit-card.swift` (the hover card after the pointer rests,
  with two settings, Hover cards on or off and the delay, 100 to 2000 ms, under Settings) and `Support/flow-layout.swift`.
- **Menus**: a commit has checkout (detached), create branch and tag here, merge into the current branch, rebase it onto this commit,
  cherry-pick, revert, reset (soft, mixed, hard), copy hash, copy message and open on the remote. A branch, remote, tag or stash badge
  has the actions listed for its kind above, plus undo last action.
- **Tests**: Kit write, history, undo and reflog tests on fixture repositories (each action against real git, including refusals),
  parity tests for the parsers and the web address against the extension's own code, and the card readers. The suite is now 213
  tests in 51 suites.
- **The test suite hang, found and fixed.** An unfiltered `swift test` hung although all tests passed when run in groups. A sample of
  the test process showed the dispatch thread limit (64) reached with every thread blocked in a synchronous wait: the git runner held
  one thread per call while it waited for the process and for two reader threads, so a few dozen simultaneous calls left the readers
  nothing to run on. The runner now waits without a thread: output is read by handlers, the exit by a termination handler, and the
  call resumes when the process, the output and the error output have all ended (`Execution` in `Core/Git/git-runner.swift`). Six
  new tests cover it: 150 calls at once, a large input and output through `cat`, a failure keeping what git said, the timeout, a
  cancelled task and a missing program. With the old runner put back, the 150 calls test hangs; with the new one, three unfiltered runs
  of the whole suite passed in about 5 seconds each. The app's own process listing (`Activities/process-list.swift`) still waits with
  `waitUntilExit`; it runs one short `ps` on a timer and is not on the git path.
- **Checked through the real app code on a scratch repository** (a debug launch option runs one menu action on the open repository
  with the questions answering themselves): 26 cases, all passing before and after the runner change. They cover checkout of a branch,
  of a remote branch with no local copy, of a tag and of a commit; creating a branch and a bad name (git refuses, nothing changes);
  a lightweight tag; merge of diverged history, fast forward and no fast forward; rebase; a clean cherry-pick and one that stops on a
  conflict (the operation stays in progress, with the message to resolve it); revert; reset hard and soft; deleting an unmerged branch
  after its second question; rename; deleting a tag; pushing a tag; deleting a remote branch; stash apply, pop and drop; undo of the
  last commit; and undo right after a stash saying nothing moved. The hover card was rendered in the real window and matches the
  extension's content (author, age, subject, first body line, hashes, files with totals, containing branches, first tag).
- **The hardware notch.** His screenshot of the real notch showed the repository chip running across the camera area and the header
  buttons missing; it came from a build older than the fix. The header now keeps a gap of the notch's width plus 12 pt each side
  (`NotchGeometry.headerGap`), and the chip is limited to the room left on each side; the activity card header uses the same gap
  (it used to run 9 pt into the notch). Measured with the notch drawn over the captures: 12.5 pt of clearance for the chip, and the
  checks card header clear. An open card did not grow when its content arrived after it opened (the checks of a pull request), so
  rows were cut off; it now follows the height of its content.
- **Deviations from the extension**: checking out a remote branch uses `checkout -b <branch> --track <remote branch>`; the extension's
  merge-check and base rows on the branch card are not ported; the rows of the Graph tab in the notch have tooltips and the menus but
  no hover card.
- **Not built in this step**: the badge hover that previews a branch's commits and dims the rest (the extension's focus bar, with
  Esc to leave it); the branch hover card (it belongs to the branch list in the side panel, step C, and its reader is ready); interactive
  rebase, "where did this go", cherry-pick onto a branch, move a branch here, pin, compare and select for compare, and release notes.
- **Not checked**: the right-click menus as pictures and a real pointer hover (the test tooling cannot right-click or hover in my copy,
  and clicking in his running build is not done); the Settings section for the hover cards; the copy actions (they would overwrite his
  clipboard) and open on the remote (it would open his browser); the name prompts' validation loop live (the Kit tests cover it); annotated
  tags and the choice of remote when there are two, live; light appearance of the cards; VoiceOver; real GitHub data in the cards.

**Step C, first part: the toolbar and the lists of the side panel (built 2026-12-16).** Also fixed in this round: a click on Settings in
the notch's gear menu did nothing. The `showSettingsWindow:` selector reaches the app's delegate in this SwiftUI version but opens
nothing; the app menu's own Settings item opens it, so `NotchController.openSettings()` runs that item, as the shortcut does (checked with
the app in the background: the Settings window opened, and it shows the Hover cards section, which had not been seen before).

- **Kit** (`Core/Write/remote-actions.swift`), after the extension's `remote-actions.ts`: `pull` (needs a branch and an upstream, says so
  otherwise; a diverged history comes back as `.diverged` and `combineWithUpstream` merges or rebases after the person chose), `push`
  (to the upstream; rejected by git and rewritten here gives `.rewritten`, rejected otherwise says to pull first; no upstream publishes to
  the only remote, or comes back as `.needsRemote` with several; no remote says so), `publish`, and `forcePushWithLease`, the confirmation
  `Confirm.forcePush` with the extension's wording. Deviations: a conflict while pulling reads "Pull stopped on conflicts. Resolve them
  in the Changes tab, then continue or abort." (the extension lets git's error through), the lease refusal is worded ("Somebody else
  pushed ... since your last fetch"), and the permission to force push is the app's own setting, Settings, Pull and push, off by default
  (the extension uses VS Code's `git.allowForcePush`).
- **App**: Fetch, Pull and Push buttons in the toolbar of the Graph and Changes views, with the number of commits behind and ahead
  (`Window/sync-toolbar.swift`); `Model/repo-model+remote.swift` asks how to combine (Merge or Rebase, worded as in the extension), which
  remote to publish to, and confirms a force push. The side panel is a set of sections under Git in the sidebar
  (`Window/sidebar-refs.swift`): Branches (with a plus for a new branch from HEAD), Remotes (grouped by remote), Tags (collapsed until
  opened, since a repository can have hundreds) and Stashes. A row has its icon, the name (it rolls on hover when cut), ahead, behind and
  merged marks; a click shows the commit in the graph (`RepoModel.reveal`: clears the search, loads up to five more pages when needed, says
  so when the commit is not in the graph), a hover raises the branch card (`Graph/branch-card.swift`: last commit, upstream, the working
  tree for the current branch, the last 14 days as bars), and a right click opens the badge menu of the graph. Open or closed sections
  are remembered.
- **Tests**: 14 new Kit tests (pull: fast forward, refusals, diverged then merge, diverged then rebase, conflicts; push: upstream,
  refusals, rejected, rewritten then force, the lease refusing, no upstream, publishing to the only remote, several remotes, no remote)
  on a bare origin and a second clone standing in for a colleague. Breaking the rewrite detection and the divergence check on purpose
  made at least four of them fail (the output showed the first four); the file was restored. 227 tests in 53 suites, all passing in about 6 seconds.
- **Checked through the real app code** on the scratch repository (debug actions `fetch`, `pull`, `push`): 11 cases, all passing. They
  cover fetch bringing the remote commit in and moving nothing, a fast forward pull, a diverged pull merged and rebased (answers 0 and 1),
  a pull with no upstream refused, a push to the upstream, a rejected push, publishing a branch with no upstream, a rewritten branch
  with force push off (refused, remote unchanged) and on (remote replaced), and a force push refused by the lease. The window was
  rendered: the toolbar with `↓1` and `↑1`, the sidebar lists, the branch card beside its row, and a reveal that selected the oldest
  commit of a 28 commit repository (its scroll could not be seen because all rows fit the window).
- **Not in this part** (the rest of step C): the Commit, Changes and Compare tabs, the view options (collapse runs, separators, first
  parent), the options of the search (modes, case, regex, author, path, range), the reflog undo dialog, branch health, pinned commits,
  the eye that hides a branch from the graph, and the base comparison and merge check rows of the branch card. Fetch, Pull and Push are not
  in the notch yet.
- **Not checked**: right clicks on the new rows and a real hover (my tooling cannot do either in my copy), a pull or push that needs a
  credential or an SSH key, a server side hook that rejects a push, a repository with hundreds of branches or tags, light appearance and
  VoiceOver for the new rows.

**Step C, second part: search, view options, compare, reflog, branch health, pins, the eye, the branch card, icons (built 2026-12-17).**
The extension's side panel has the tabs Commit, Changes and Compare. In the app they are the Changes and Compare sections of the sidebar
and the details inspector, so no tab bar was built; that is a deviation, not a gap.

- **Search options** (Kit `Core/Search`, `Core/Git/search-args.swift`, `parse-log-body.swift`, `parse-matches.swift`, `Core/Read/read-search.swift`;
  app `Model/repo-model+search.swift`, `Search/*`): the modes (message, content, hash), case, regex, author, path and date range, the hit
  rows with the matched text marked. 14 tests, among them parity with the extension's own code for the argument building and the marks.
  Checked in the real window on a scratch repository with `GITATLAS_SEARCH` and `GITATLAS_SEARCH_OPTS`.
- **View options** (Kit `Core/Graph/buckets.swift`, `list-rows.swift`; app `Graph/view-options-menu.swift`, `list-row-views.swift`): show
  remotes, tags, stashes, first parent only, fold runs of plain commits (2 to 9, the extension's default is 2), and date headings. A run
  is one row with a count, a pinned, selected or head commit breaks it, and a click opens the run. 5 tests. Checked live with
  `GITATLAS_VIEW=collapse,headings,runs=2`: run rows and the TODAY to NOVEMBER headings, the lanes continuing through them.
- **Compare** (Kit `Core/Read/read-compare.swift`, `Core/Git/parse-merge-tree.swift`, `Core/Search/merge-text.swift`; app `Compare/*`,
  `Model/repo-model+compare.swift`): Base and Compare pickers with a swap button, the modes Tips, Since split and Working tree, a banner
  that tries the merge with `git merge-tree` (nothing is changed) and names the files that would conflict, the commits only on each side,
  and the changed files as the same folder tree as Changes (conflicts first) whose files open as diffs in the bottom panel. The graph's
  branch menus have "Compare with <current>". 9 tests; breaking the merge-base revisions made them fail, the file was restored.
  Checked live: main against feature/rate-limiter in two modes, the conflict banner naming one file, the tree, and a file's diff in the panel.
- **Undo and reflog, Branch health** (Kit `Core/Read/read-health.swift`, `Core/Git/parse-health.swift`, `protect.swift`,
  `Core/Graph/health-filter.swift`, `Core/Write/health-actions.swift`; app `Dialogs/*`, `Model/repo-model+dialogs.swift`, `Graph/tools-menu.swift`):
  a Tools menu in the Graph toolbar and a Git menu in the menu bar open two sheets. The reflog sheet lists where HEAD has been (kind,
  text, hash, age) with Restore, Branch and, at the top, Undo; the health sheet lists branches or remote branches with the filters
  All, Merged, Gone, Stale and Unmerged and their counts, a name filter, the branch they are compared with (automatic or chosen), the
  Merged, Gone, Stale and Local only marks, ahead and behind, and protected branches (checked out, main, release) that cannot be
  ticked; Delete asks once, in the extension's words, and says what was kept. 11 health tests, among them parity with the extension for
  the protection rule and the confirmation text (the first one caught my paraphrase). Checked live: both sheets rendered on a scratch
  repository, with the ticked rows and a disabled Delete when nothing is ticked.
- **Pinned commits and the eye** (Kit `Core/Model/pin-models.swift`, `Core/Graph/pins.swift`; app `Model/repo-model+pins.swift`,
  `Window/sidebar-refs.swift`, `Graph/commit-menu.swift`): "Pin Commit..." (asks for a note) or "Unpin Commit" in the commit menu; a Pinned
  section above Branches shows the subject and the note, a click shows the commit in the graph, a right click edits the note or unpins;
  pins are kept per repository in the app's settings, never in git, newest first, and a pin breaks a folded run. The eye appears on a
  branch or remote branch row when the pointer is over it, or stays (struck through, the row dimmed) while the branch is hidden; showing
  the last hidden branch goes back to "all branches". The Branches chip now reads "8 of 10" instead of being cut. The commit
  menu also gained "Compare with HEAD" and "Compare with Working Tree". 8 tests; removing the go-back-to-all rule made one fail, the
  file was restored. Checked live: two pins with a note, two hidden branches (rows dimmed, their commits gone from the graph), the chip.
- **Branch card rows** (Kit `Core/Read/read-cards.swift`): Started ("3d ago, 9 commits after it left origin/main"), Against <base> (ahead and
  behind) and Merge check (already merged, merges cleanly, or "1 conflict in <file> and N more", from `git merge-tree`), after the
  extension. The activity bars count only the branch's own commits when there is a base. 2 new tests (conflict, merged, clean, itself),
  a mutation on the merged rule made them fail. Checked live: the card of a branch that conflicts with main.
- **A crash fixed in `GitRunner`**: the runner wrote a command's input on a background thread, and a git that exited before reading it
  (a failed command) turned the write into SIGPIPE, which ends the whole process. Two back to back runs of the suite died from it, so
  the app could have too. The write end of the pipe now has `F_SETNOSIGPIPE`, and a test runs a command that exits at once with a
  large input; it killed the test process before the fix and passes after. Three back to back runs of the suite pass.
- **App icon** (`tools/make-icon.py`, `App/GitAtlas/AppIcon.icon`, `Assets.xcassets`, `design/icon`): built from the extension's icon (a
  dark rounded square with a blue trunk and three nodes in front of a teal branch). The Icon Composer bundle (glass layers, dark
  appearance) is what macOS 26 and later draw; `AppIconClassic.appiconset` (16 to 512 at 1x and 2x, a heavier mark at 32 and below)
  and `GitAtlas.icns` cover older systems and Finder previews; `MenuBarGlyph` is a template image for the menu bar item. The
  `.icon` compiles with `actool` without warnings, the product has `AppIcon.icns`, `Assets.car` and `CFBundleIconName`, and the system's
  own render shows the right picture. Not seen: the tinted and clear appearances, and the menu bar glyph in the real menu bar.
- **Tests**: 277 in 63 suites, three runs in a row, about 11 seconds each.
- **Deviations and gaps**: no keyboard shortcut for pinning (the extension's is P), no "Select for compare", no Commit tab; the
  health sheet has no per-row author filter; the reflog shows "No description" for an entry whose subject is empty (a scratch
  repository made by hand had two). Fetch, Pull and Push are not in the notch, and the notch gets no hover cards (Anørak's decision).
- **Not checked**: right clicks and real hovers (my tooling cannot do either in my copy: the commit and branch menus, the Pinned row menu,
  the eye on hover), pressing Restore, Branch, Undo or Delete in the sheets (the Kit tests cover the flows; the app only asks and calls
  them), the remote tab and the base menu of the health sheet, Compare in Working tree mode and its swap button, light appearance of the
  new sheets, VoiceOver for them, and a repository with hundreds of branches.

### Step D: the pull request depth (built 2026-12-17, checked against the local stand-in, not against real GitHub)

What exists:

- **Kit** (`GitAtlasKit/GitHub`): `pull-conversation.swift` reads, with a second lazy GraphQL query, the description as GitHub's own `bodyHTML`, issue
  comments, reviews (approved, changes requested, commented, dismissed, pending), review threads with their diff hunk and resolved or outdated
  state, labels, assignees, `mergeStateStatus`, the commit count and who merged it. It is apart from the inspector's query, so a field a server
  does not know fails the panel and not the inspector. `pull-file-patches.swift` reads the REST files endpoint (100 a page, 5 pages) and turns a
  patch into the diff the panel already shows; a file without a patch says why. `pull-page.swift` and `pull-page-css.swift` build the page: every
  value is escaped except GitHub's own sanitised `bodyHTML`, and the page carries a policy that allows no script, no frame, no form and images only
  from https. 11 new tests; the escaping test fails when the title is left unescaped (checked, file restored byte for byte).
- **App**: `PullPanel` under the table (its own `BottomPanel` with its own remembered height), a WKWebView with JavaScript off and links opened in
  the browser, a Conversation switch, and the diff of a file clicked in the inspector (highlighted there). Selecting another pull request goes back to
  the conversation. A toolbar button shows or hides the panel.
- **Diff**: added and removed lines are the colour at 22 percent (20 in dark) with a stronger number column that runs the line's whole height, as
  on GitHub (light defaults `#2da44e` and `#d1242f`, dark `#3fb950` and `#f85149`). Settings, Diff: the layout a diff opens in, the colours for light
  and dark, a sample of each, and Reset. The header's switch changes one view only and resets when another file opens.
- **Settings**: General (appearance, open at login through `SMAppService`) now comes first. The Settings window follows the appearance setting.
- **Stand-in**: `tools/github-board.mts` has an invented conversation for two pull requests and patches for their files (one file without a
  patch); `tools/mock-github.mts` serves them (`reviewThreads(first` in the query picks the conversation, `/repos/<o>/<r>/pulls/<n>/files` the files).

Checked in my copy: the page (light and in a browser, whole page), the panel in light and dark, a file diff inline and side by side, the
inspector highlight, Settings in light and dark with the samples, Kit suite 288 tests in 66 suites, Release build.

Not checked, or left out:

- **Real GitHub**: the GraphQL field names come from experience; the docs fetch only returned the REST page (files, `patch`, 3000 files, per page
  100), the GraphQL reference pages came back as their index. A wrong name would fail the conversation query with an error message in the panel.
- **Images** in a private repository's description may need the token; none was loaded in the checks.
- Clicking a link, the refresh and close buttons, the toolbar toggle, VoiceOver, thousands of comments (only 50 comments, 50 reviews and 30
  threads are read, and the page says how many more are on GitHub).
- **Inbox**: a notification for a pull request has no panel; only the Pull requests places do.
- **Pull request file diffs** are unified patches without word highlights or syntax colours.
- **Open at login** was not switched on or off in the checks (it registers the running copy with the system).

### Spike 0

| # | Item | Result | Open |
| --- | --- | --- | --- |
| 1 | Signing | Done on the personal team: Xcode signs, team prefixed app groups work between the app and the sandboxed extension, `group.*` ones did not get into the profile (cause not isolated), the time sensitive entitlement was allowed. | The company team (his call), Developer ID, notarisation. |
| 2 | Live Activity | Starts from an accessory app with a visible panel, updates and ends from the background, drawn in the menu bar on a display without a notch and on the notch MacBook (right of the notch). | A build run from Xcode, the other displays. |
| 3 | Notch panel pointer events | Enter, exit, move, click and global monitors work on a stand-in panel and on the real notch, also over a full screen window. The panel followed the lid and the displays being unplugged and plugged in. A second run on 2026-12-16 as an accessory app (no Dock icon) on the real notch: 9 clicks on the panel, none took focus from the frontmost app, also after a display change. In Mission Control the panel reported itself covered and got no events, then came back. | Stage Manager (it could not be turned on on this Mac), where a click lands in Mission Control, mirroring. |
| 4 | FSEvents | Measured, the rules are in Architecture. | None. |
| 5 | GitHub sign in | Token route chosen. github.com: a classic token passed `/user`, `/notifications` and GraphQL, 60 s poll interval, no SAML header. | Done on the tenant too: 200 on all three, no SAML header, the expiry header is shown. |

Lid-open test, for the open items of rows 2 and 3. The Mac has been docked with the lid closed, so no notch screen
exists. Anørak opens the lid, then:

1. The built-in display shows up as another display. That is the first display change the pointer spike logs.
2. `bundle-pointer.sh` builds `PointerSpike.app`; `open -a PointerSpike.app --args 600` puts its panel over the real
   notch, logs enter, exit and click, and places the panel again on every display change.
3. The Live Activity spike (`spike0/live-activity`, installed in `~/Applications`) shows by screenshot where the
   system draws an activity on a notch Mac.
4. Second display and hot plug: with the spike running, unplug and replug one external display, then close and open
   the lid. The log says what the panel did.

## Decisions

Answered on 2026-12-16, after the mock-up was approved:

1. **Signing**: both a personal team and the company team. Xcode on this Mac knows only the company team today (a
   paid company team, no personal team). The personal team has to be added in Xcode by Anørak. Update 2026-12-16:
   the personal team was added and carries the spike. The company team is pinned for now, in his words, and a company
   repository may be added later; nothing is needed from him until distribution (Developer ID, notarisation) matters.
2. **GitHub sign in**: first both device flow and a token. Revised later the same day: the app asks for a dedicated
   token and keeps it in the Keychain, the way he described Omarchy on Linux doing it (what Omarchy does was not
   found in documentation, so this is my reading: a token the app asks for, checked on entry, with its scopes and
   SAML state shown). No OAuth app is needed for v1. The device flow is parked until he asks for it. `gh auth token`
   stays a convenience.
3. **Reference**: NotchNook (confirmed). BoringNotch was only used to see how a notch panel behaves.
4. **Two presentations**: the system Live Activity stays beside the notch, chosen by the setting Notch, Menu bar or Both.
5. **Extended graph**: board 3 becomes the expanded state of the Graph tab. The table stays the default open state.
6. **Minimum macOS**: 27.0 if possible, 27.3 otherwise. ActivityKit for a Mac app is 27.3 only, so the deployment target is
   27.0, the system Live Activity sits behind an availability check for 27.3, and the notch carries the activities on 27.0
   to 27.2. Confirmed at compile level on 2026-12-16: guarded code and a widget bundle typecheck at 27.0. Running on 27.0 to
   27.2 cannot be tested on this Mac.
7. **Placement** (2026-12-16, after the lid was opened): the notch UI always lives on the main display. If that display
   has a hardware notch, the UI extends it. If not (an external display, or a MacBook without a notch), the app draws an
   artificial notch at the top centre. An option turns the artificial notch on or off, so a Mac that is docked with the lid
   closed still has the notch UI. Default: on, my choice, he did not say. The mock-up needs the option on the Settings board
   and a board of the artificial notch on an external display before this is built. Which display is main changes with
   the lid (the built-in with it open, the AW3423DWF with it closed here), so the app follows the main display on every
   display change.
8. **Liquid Glass** (2026-12-16, his request during milestone 2: "make full use of the liquid glass design from Apple"): the
   app uses the system's own containers, so the glass comes from the platform and not from drawn imitations. A split view
   gives the floating sidebar, the unified toolbar carries the Branches menu, the status line in a capsule in the middle, the
   details switch and the system search field, commit details are an inspector, the commit box is a glass card floating over
   the bottom of the Changes list, buttons use the glass and prominent glass styles, the small stage button on a row is a
   glass circle, and the table and group headers use the bar material. The content stays plain: the graph, the rows and the
   file lists are not glass, and glass is not stacked on glass. This replaces the opaque dark surfaces of the window boards
   (sidebar, 44 pt top bar, fixed 320 pt right pane, right-hand commit box). The notch boards, widgets and notifications are
   unchanged. The graph colours, badges and selection tint stay as on the board.

9. **Tooltips and right click in the notch** (2026-12-16, his request): everything that has a button, a tooltip or a menu in the
   window has them in the notch too, and a right click pins the panel.
10. **Commit messages with Copilot, like the extension** (2026-12-16, his request, not built): the extension asks VS Code's
    own Copilot access (`vscode.lm.selectChatModels({ vendor: 'copilot' })`), which a native app does not have. Everything
    around the model call can be ported and tested against the extension's code: the prompt and its rules, the patch splitting
    and size budget, the files that are left out (lock files, files that may hold secrets), amend, the cleaning of the reply, the
    consent dialog (what is sent, with Send and Send and do not ask again) and the three settings (enabled, confirm before
    sending, model). The model call itself has these routes, see RESEARCH.md section 10: the Copilot command line tool run as a
    subprocess with `-p` (installed on this Mac, uses its own login, keeps session history on disk), the same with its own
    token and state folder, or no route. GitHub Models, the other direct API, is retired according to GitHub's docs.
    He chose the command line tool and then parked the feature until the end (milestone 8). Built 2026-12-22 (see
    milestone 8 under step E). What the trial runs showed is in RESEARCH.md section 10.

## Risks

- The system Live Activity is seen in the menu bar on a display without a notch. On a notch MacBook it is only known
  from Apple's text, and the boards draw it that way.
- A Live Activity request needs an installed, registered app, which a plain Xcode run may not give (not tested).
- An artificial notch on a display without one has no camera housing to avoid, so it must not cover menu bar items of other apps by surprise (untested).
- Time sensitive: the personal team's profile allowed the entitlement. Delivery as time sensitive, the company team and
  Developer ID distribution are untried.
- The panel covers menu bar space next to the notch while it is open or compact.
- A token on the tenant may need SAML authorisation before it works: his token did not (no `x-github-sso` header), another token or tenant might. The sign in view shows the header when it is there.
- The browser sign-in (device flow) was only run against a stand-in. Whether `<tenant>.ghe.com` serves `/login/device/code` on its web host is an assumption.
- Copilot: the message for a missing Copilot sign-in is unknown, and the prompt is an argument of the tool's process, so it is readable in the process list while it runs.
- GitHub polling lags by its interval and counts against the API limit, which grows with the number of repositories.
- The widget reload budget makes widgets a summary, not a live view.
