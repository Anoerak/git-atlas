# Git Atlas for macOS

A native macOS 27 app that joins two VS Code extensions: Git Atlas (the git graph, branches, working changes)
and PR Overview (pull requests, review state, checks, the GitHub inbox).

It shows them in the notch, as Live Activities, as widgets and notifications, and in a window.

![The window on the commit graph, with made-up data](../../docs/images/macos/graph.png)

[More screenshots](../../README.md#screenshots). They come from a Debug build on the sample repositories and the stand-in server, with
the launch options below.

## Install

Download `GitAtlas-<version>.zip` from the [releases](https://github.com/Anoerak/git-atlas/releases) or the
[Downloads page](https://anoerak.github.io/git-atlas/downloads.html), unzip it and move Git Atlas to Applications. It needs a Mac with
Apple silicon and macOS 27 or later; the system Live Activity needs 27.3. To build it yourself, see "Build and run the app" below.

## Status

Mock-up approved, spike 0 run (open items need Anørak), milestones 1 to 6 built: `GitAtlasKit` reads a repository and its rows
equal the VS Code extension's, and `App/` is a window in Liquid Glass with the Graph and Changes views, staging and commit, and
Pull requests and Inbox views that sign in with a token, and a notch panel (rest, open with the four tabs, the extended graph) with a
menu bar item. Milestones 3 and 4 were checked against a local stand-in server, not yet against real GitHub, and the notch only on
the artificial notch of a docked Mac. Milestone 5 added the activities (a stopped rebase or merge, a push, running checks, a merge, a review
request) in the notch and the notifications. Milestone 6 added seven widgets and three controls, the system Live Activity behind the
Menu bar setting, and a `gitatlas://` link scheme. A first try of the app showed that the window still lacks most of the extension's
actions (context menus, branches, tags, stashes, fetch, pull, push, reflog undo, branch health, the view and search options) and that a
file's diff and a richer pull request view were missing. Milestone 6b (PLAN.md) adds them step by step; the diff panel (inline or side by side)
is built, step B (the commit and branch menus, the actions behind them, the commit hover card) is built and its actions checked
through the real app code on a scratch repository, and step C is built: Fetch, Pull and Push in the toolbar, the branches, remotes, tags,
stashes and pinned commits in the sidebar with the branch hover card and the eye that hides a branch, the options of the search and of the
view, Compare, the reflog and branch health sheets, and the app icon. Step D is built: a panel under the pull requests table shows the pull
request as GitHub renders it (description, comments, reviews, review threads, merge state) or the diff of a file picked in the inspector. Diff
colours and the default layout are settings, and Settings has General (appearance, open at login). [BETA.md](BETA.md) describes the first installable build (0.1.0 beta 1: install, what is in and out, what was not checked). The interactive rebase editor of step E is built (a sheet from the graph menus). Release notes for a branch or tag, "where did this go", GitHub sign-in with an SSO action and a browser sign-in, and commit messages and pull request text written by the assistant you pick (Claude, OpenAI, Gemini, GitHub Copilot or a command of your own) are built too. Move branch here, cherry-pick onto a branch and the merge preview are built too, which completes step E.

File, New Window (Command N) opens another window with its own repositories, selected repository, page, view and pull request and
inbox filters. A repository is in one window only: opening it again, or following a link or a notification to it, goes to that window.
The open windows and their repositories come back at the next start. Closing a window drops its repositories from that list while
another window is open; the last one closed keeps them. The menus, the notch and the menu bar item act on the window you were last in,
and the widgets, activities and counts cover all of them.

Settings, General (and the View menu) has a look for the windows: the system's own, Catppuccin Mocha or Latte, Nord, Dracula or
Gruvbox. A look brings its own light or dark; the notch and the widgets keep their own colours. The app icon has the same
choices and a grey one. It changes in the Dock and the app switcher while Git Atlas runs: Finder keeps the shipped icon.

Settings, General, Updates (off until chosen) and the app menu's Check for Updates look for a newer release on GitHub, without
your token. A download is kept in Downloads only when it has the size and SHA-256 GitHub lists, and is marked as from the web,
so Gatekeeper checks the app that comes out of it. Installing it is yours: unzip and move it to Applications.

Before a commit, the app warns about files that look like secrets: by name (`.env`, private key and credentials files) and by
well known formats (private keys, and the tokens of GitHub, GitLab, AWS, Slack, Stripe, Google, npm and others). Tools, Find
Secrets reads every commit of every branch and tag for the same. Everything happens on the Mac, no value is shown or kept, and a
finding can be dismissed for that repository. It knows only those names and formats: finding nothing does not mean there is
nothing. A file that holds one is also left out of what goes to the assistant.

Tools, Remove a File from History (also offered on each finding) takes files out of every commit of every branch and tag, and
needs nothing installed. A commit that does not change keeps its id and signature, a rewritten one loses the signature, and a
commit left empty stays. It previews first, offers a backup bundle, and is refused while stashes, other worktrees, changes or an
operation in progress would get in the way. The force push is a separate step: it replaces only what the remote already had, and
fails as a whole for a remote where someone else pushed in the meantime. Delete Old Commits then drops the old ones from this
Mac. Other clones, forks and GitHub's pull request refs and caches can keep them, so a leaked secret has to be revoked. For a
file in Git LFS only the pointer is in git: the content stays in the LFS stores, on the Mac and on the server.

The app, its notices and its widgets are also in 15 other languages, the ones the Linux app has. The language is chosen in Settings, General
(or follows the system) and applies after a restart; the widgets follow the system. The translations are machine made and not reviewed by
native speakers. What goes to others stays English: the bug report, the request to the assistant, release notes and git's own messages.

The text lives in three string catalogs: `App/GitAtlas`, `App/GitAtlasWidgets` and `GitAtlasKit/Sources/GitAtlasKit/Resources`. Code in
the Kit looks text up with `bundle: .module`. Only literals the compiler can see are extracted, so a choice between two sentences needs a
`String(localized:)` on each branch, and a number that names something (a pull request) is passed as a string to keep it ungrouped.

- [PLAN.md](PLAN.md): architecture, milestones, activities, notifications, the decisions still open.
- [design/research/RESEARCH.md](design/research/RESEARCH.md): what macOS 27.3 allows, what needs a workaround, what is not possible, with sources.
- [design/mockup](design/mockup): the generator of the 16 mock-up boards (notch states and an extended graph variant, Live Activities, widgets, notifications, the window, settings).
- [design/research/spikes](design/research/spikes): two small scripts that measured the notch and tried a panel over it.
- [spike0](spike0): throwaway code for spike 0. `live-activity` starts a Live Activity from an accessory app (`build.sh` builds,
  ad hoc signs and installs it in `~/Applications`), `fsevents` measures file events on a large repository, `notch-pointer`
  logs pointer events on a panel over the notch (`bundle-pointer.sh` makes an app of it), `github-auth` checks a token
  against a host (run by Anørak), `signing` is a small Xcode project (app plus widget extension) that shows which capabilities
  a team can sign (`build-signed.sh`).

- [GitAtlasKit](GitAtlasKit): the Swift package. `Core` ports the extension's read side (git runner, parsers, lane layout,
  badges, graph rows, status, operation state, commit details, the reflog, the commit and branch cards), the write actions (stage,
  unstage, discard, commit, amend, checkout, branches, tags, stashes, merge, rebase, cherry-pick, revert, reset, undo) and a file watcher. `Views` has the lane drawing. `GitHub` ports the PR Overview extension's data side (queries, mapper, sections,
  notifications), avatars, the file tree, and a GraphQL and REST client with a Keychain token store. The git runner waits without
  holding a thread. 347 tests in 82 suites, among them parity tests against the extensions' own code, plus opt-in tests on a real repository.
- [App](App): the macOS app, milestones 2 to 6. A split view with the system's glass sidebar, toolbar and inspector, the graph
  table, a Changes list with a glass commit card, the Pull requests table and the Inbox, the notch panel (with the activities, their cards and the notifications) and the menu bar item, and a diff panel under the graph and the changes. `GitAtlas.xcodeproj` is generated by
  `tools/gen-xcodeproj.py`. `App/GitAtlasWidgets` is the sandboxed widget extension: widgets, controls and the Live Activity, all
  reading a snapshot the app writes into the app group.
- [tools/call-core.mts](tools/call-core.mts): calls one pure function of the extension with JSON arguments and prints the result, for
  the small parity tests (`node tools/call-core.mts core/format/remote-url.ts commitUrl '["git@github.com:a/b.git","abc"]'`).
- [tools/install-app.sh](tools/install-app.sh) and [tools/gen-installed-scheme.py](tools/gen-installed-scheme.py): the system Live Activity
  starts only from an app in `~/Applications`. The script copies a built app there; the generator writes a per-user Xcode scheme,
  "GitAtlas (installed)", that builds, copies and runs that copy. Quit the running copy before building with it.
- [tools/make-icon.py](tools/make-icon.py): draws the app icon from two layers (the trunk and the branch of the VS Code extension's icon) and
  writes the Icon Composer bundle `App/GitAtlas/AppIcon.icon` (glass layers, a dark appearance), the asset catalog `App/GitAtlas/Assets.xcassets`
  (the classic sizes and the menu bar glyph) and `design/icon` (the `.icns`, a 1024 px PNG, a PDF glyph, the layer SVGs and a preview sheet).
  Needs `rsvg-convert` (`brew install librsvg`) and `iconutil`; `python3 -I tools/make-icon.py` rewrites all of it.
- [tools/dump-core.mts](tools/dump-core.mts): runs the extension's own code on a repository and prints its rows and status as JSON,
  for the parity tests. Needs Node 24 and the extension in `apps/vscode` of this repository (or `GIT_ATLAS_EXTENSION`).
- [tools/make-harbor-fixture.mts](tools/make-harbor-fixture.mts): builds the mock-up's invented repositories in a folder, so the
  window can be compared with the boards.
- [tools/mock-github.mts](tools/mock-github.mts): a stand-in for the GitHub API on 127.0.0.1 with the mock-up's invented pull
  requests and notifications (`node tools/mock-github.mts <port>`, `MOCK_EXTRA=<n>` adds n more review requests to test a long list, `MOCK_FILES=<n>` gives one pull request n changed files in pages of 100; while it runs, `GET /__mock/add-review`, `/__mock/fail-checks` and `/__mock/merge?n=409` make a new review request, fail the checks of #421 and merge a pull request, so the activities can be tried),
  so the app can be tried without a real token. It accepts only the made-up token `mock-token` and serves a generated avatar.
  `tools/github-board.mts` is the data, `tools/dump-github.mts` and `tools/dump-tree.mts` feed the parity tests.

## Run the tests

```bash
cd GitAtlasKit
swift test
```

Without node or the extension the parity tests are skipped and say so. A test that runs node blocks its thread, so its suite
takes the `.callsNode` trait, which keeps it off the threads the other tests need; without the trait the test fails and says so.
To compare against the extension on a repository of your own (read only):

```bash
GIT_ATLAS_PARITY_REPO=/path/to/repo swift test --filter RealRepositoryParityTests
```

## Build and run the app

The app is signed with an Apple Development certificate. The team id is not stored in the project, pass your own:

```bash
xcodebuild -project App/GitAtlas.xcodeproj -scheme GitAtlas -configuration Debug DEVELOPMENT_TEAM=<team id> -allowProvisioningUpdates build
```

A debug build reads launch options from the environment: `GITATLAS_REPOS` (colon separated repository paths, not remembered),
`GITATLAS_NOW` (a fixed clock such as `2026-12-15T18:00:00`), `GITATLAS_SECTION=changes`, `GITATLAS_SELECT=<hash prefix>` and
`GITATLAS_WIDTH=<points>`, `GITATLAS_HEIGHT=<points>`, `GITATLAS_PLACE=pulls|mine|drafts|all-open|inbox|inbox-all`,
`GITATLAS_APPEARANCE=light|dark|system`, `GITATLAS_DIFF=<staged|unstaged|untracked|conflicted|commit>:<path>` (opens that file's diff; for a
commit it is the selected commit's file), `GITATLAS_RENDER_WIDGETS=<folder>` (writes every widget as a dark and a light PNG from the snapshot the app
wrote), `GITATLAS_REPORT=<path>` (after 15 s writes what the snapshot, the placement and the Live Activity host hold), `GITATLAS_QUIET=1`
(acts as if quiet mode were on), `GITATLAS_NOTCH=open` (opens the notch and keeps it open) with
`GITATLAS_NOTCH_TAB=Graph|Changes|Pull requests|Inbox`, `GITATLAS_ARRIVAL_HOLD=<seconds>` (how long a card that opens by itself stays), and `GITATLAS_GITHUB_BASE=<url>`. `GITATLAS_MOCK_TOKEN=<made-up token>` signs in to the stand-in
without the form, and only while the GitHub base is a loopback address. A run with `GITATLAS_GITHUB_BASE` keeps its settings (columns,
sort, folded groups, appearance) in a separate defaults suite, `dev.gitatlas.GitAtlas.standin`, and its token in a separate Keychain
item; clear those two to reset a test run. Never delete the `dev.gitatlas.GitAtlas` defaults domain: it holds the real session's host.
The width and height options each keep applying for 15 seconds, and `GITATLAS_SELECT` and `GITATLAS_DIFF` run after them, so leave the size
out when using those two.
The system Live Activity (Settings, Notch, Menu bar, Both) starts only from an app installed in `~/Applications`, not from a build folder,
and needs macOS 27.3: build with the "GitAtlas (installed)" scheme (`python3 tools/gen-installed-scheme.py` writes it once), or run
`tools/install-app.sh <built app>`. Settings says so when the app runs from somewhere else. `tools/build-install.sh` builds Release and installs it
in one go (`DEVELOPMENT_TEAM=<team id>` if the project has none; quit a running Git Atlas first).
More debug options: `GITATLAS_PULL=<number>` selects a pull request (with `GITATLAS_PULL_FILE=<path>` it opens that file's diff in the panel, and
`GITATLAS_PAGE_DUMP=<file>`, `GITATLAS_GUIDE=<page>`, `GITATLAS_SETTINGS_TAB=<name>` writes the conversation page's HTML), `GITATLAS_SECTION=graph`, `GITATLAS_AVATAR_BASE=<loopback url>` (sends the picture lookups to the stand-in, which answers
for hashes ending in 0 to 7), `GITATLAS_ROLL=1` (long names start rolling), `GITATLAS_CARD=<hash prefix>` (raises that commit's hover card without
a hover), and `GITATLAS_ACT=<action>:<argument>` (runs one of the graph menus' actions on the open repository, see `Debug/launch-actions.swift`)
with `GITATLAS_AUTOCONFIRM=1` (the questions answer themselves), `GITATLAS_ANSWER=<text>` (what a name prompt gets) and
`GITATLAS_ACT_OUT=<file>` (receives `done` or `failed: <message>`); the actions include `fetch`, `pull` and `push`. `GITATLAS_BRANCH_CARD=<branch name>`
raises that branch's card in the sidebar, `GITATLAS_REVEAL=<revision>` does what a click on a branch or tag there does,
`GITATLAS_SEARCH=<text>` with `GITATLAS_SEARCH_OPTS=mode=content,case,regex,author=<x>,path=<x>,range=<week|month|quarter|year>` opens the search,
`GITATLAS_VIEW=collapse,headings,runs=<n>,firstParent,noRemotes,noTags,noStashes` sets the view options, `GITATLAS_SECTION=changes|graph|compare` opens that
view, `GITATLAS_COMPARE=<base>..<target>[,mode=tips|merge-base|working-tree]` (with `GITATLAS_COMPARE_FILE=<path>`) opens Compare,
`GITATLAS_DIALOG=reflog|health` opens a sheet (`GITATLAS_HEALTH=kind=remote,filter=gone,query=<x>,tick=all|<branch>` sets the health one),
`GITATLAS_PIN=<hash prefix,...>` pins commits (the note is `GITATLAS_ANSWER`), `GITATLAS_HIDE=<branch,...>` hides branches from the graph,
`GITATLAS_NOTCH_CARD=<activity id prefix>` opens the notch on that card, and `GITATLAS_OPEN_SETTINGS=<seconds>` presses the gear menu's Settings entry.
The app writes to the repositories it shows, so try staging and commit on a copy.

To try Pull requests and Inbox without a real token, start the stand-in and point the app at it, then type `mock-token` in the
sign in form, or set `GITATLAS_MOCK_TOKEN=mock-token` (a stand-in run keeps its token in a separate Keychain item, so a real one is never touched):

```bash
node tools/mock-github.mts 8931
GITATLAS_GITHUB_BASE=http://127.0.0.1:8931 GITATLAS_NOW=2026-12-16T10:00:00 open -n <path to GitAtlas.app>
```

With a real token, run the app normally, enter your host (github.com or `<tenant>.ghe.com`) and a classic token with the `repo` scope.

## Make the download

The downloadable app is built on the maintainer's Mac, from a committed checkout, signed with a Developer ID and notarized by
Apple. Store the notary credentials in the Keychain once (the command asks for them), then build:

```bash
xcrun notarytool store-credentials git-atlas-notary
```

```bash
make macos-release TEAM=<team id>
```

It writes `dist/GitAtlas-<version>.zip` and prints the two commands that attach it to the release and rebuild the Downloads page.
`tools/build-release.sh --no-notarize` checks the build and signing without credentials, and marks the file as not for publishing.

## Rebuild the mock-up

The boards are generated, not drawn by hand. Node 24 and Chrome are needed. `render.mjs` writes the boards and a
screenshot of each to the folder you give it. It also needs the design canvas runtime next to the output as
`project/support.js`.

```bash
cd design/mockup
node render.mjs /tmp/git-atlas-macos-mockup
```

Sample data is invented (a repository called harbor-api, four people). Nothing in it is real.
