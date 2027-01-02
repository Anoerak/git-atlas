# Git Atlas for Linux: plan

Written 2026-12-22. The macOS app (`../macos`, its `PLAN.md`) is the reference for what the product does; this file is only what is
different on Linux. The dated records of what was run for each step are the author's work log and are not part of the repository; this
file keeps the decisions, the milestones, what is not verified and the list of what the macOS app has that Linux lacks.

## Decisions

1. **Rust with GTK4 and libadwaita** (his choice, 2026-12-22, over a Swift core with a GTK window and over a TypeScript web window). The git and
   GitHub logic is therefore written again in Rust, ported from GitAtlasKit with the same format strings and rules. The VS Code extensions'
   TypeScript core stays the arbiter: parity tests will compare the Rust output with the extensions' own code, as the macOS tests do with
   `tools/dump-*.mts`, not with the Swift Kit.
2. **Arch first, and it has to work perfectly on Omarchy 4**, started from its launcher; Fedora second (his words, 2026-12-22).
3. **App id `dev.gitatlas.GitAtlas`**, the same as the macOS bundle id. It is the Wayland `app_id`, the name of the `.desktop` file and of the icon.
4. **Three crates.** `atlas-core` has no UI and two dependencies, both with his OK (2026-12-22): libc, to signal a whole process group, and
   `notify` with its default features off, for inotify (decision 10). It builds and tests without GTK. `atlas-github` has no UI and no
   network code of its own; its one dependency besides `atlas-core` is `serde_json`, with his OK (2026-12-23, from the offline cache).
   `atlas-gtk` is the window, and it brings the real HTTP transport (libsoup, already a dependency).
5. **No notch.** The nearest surfaces, checked on his machine with `design/research/omarchy-check.sh`: a Quickshell plugin (QML,
   `omarchy plugin add`) for the counts and a panel, freedesktop notifications (the name is on the bus), a tray icon (a StatusNotifierHost
   runs in the shell). Out of scope in this first draft, written by me and not decided by him: Live Activities, widgets, Liquid Glass.
   He asked on 2026-12-23 where the notch, the Live Activities and the menu bar item stand, which reopens it: see item 16.
6. **Tokens go to the Secret Service, never to a file.** One runs on his Omarchy machine (gnome-keyring, `org.freedesktop.secrets`); whether it is
   unlocked at login was not checked. It is reached through libsecret, called by hand (his choice, 2026-12-23): three password calls and a
   schema, in `atlas-gtk/src/github/secret.rs`, so nothing was downloaded. On a machine with none, the fallback is his decision.
7. **File names are snake_case** for Rust modules (the language requires it), kebab-case elsewhere.
8. **Two architectures.** His Omarchy machine is aarch64 (Arch Linux ARM, Omarchy on a Mac with Apple silicon), the usual Arch is
   x86_64. Packages must build for both; the L0 container run was x86_64 only. Since 2026-12-30 the Release workflow builds the Arch
   package and the RPM for x86_64 and a job adds the RPM for aarch64 (it ran on GitHub the same day; the file was not installed). The same job
   builds the Arch package for aarch64 too (ticket 159), in the root file system of Arch Linux ARM after a check of its signature, since the
   official Arch image is x86_64 only; that step ran on GitHub on 2027-01-01 (the file was not installed). The AUR recipe (`packaging/aur`, not published) stays. An RPM built locally is installed and running on a Bazzite 45 machine on x86_64
   (reported by the author on 2027-01-01).

9. **Git's own messages are shown in the user's language.** A run asks for English (`RunOptions.english`, which sets only `LC_MESSAGES`,
   and moves `LC_ALL` to `LC_CTYPE` so that encoding and case folding stay) when the code matches message text, and no read does today:
   every read is format controlled. `git_message` finds the reason line in the 15 languages git translates, from a table made from
   git's catalogs. His decision, 2026-12-22, after the first version forced English everywhere.
10. **The watcher uses the `notify` crate on inotify.** His decision, 2026-12-22, after the GIO monitor was measured not to see inside
   subfolders. inotify has no recursion either, so the watcher keeps one watch per folder itself.

## Milestones

- **L0, a thin proof (this session).** `atlas-core`: refs reader (branches with upstream and ahead or behind, remotes, tags, HEAD, merged flag),
  7 tests. `atlas-gtk`: a window with the three lists, an Open button, an empty state and an error state. Launcher entry, icon, and
  `tools/install-user.sh`.
- **L1, the core.** Done in steps, each verified before the next.
  - Step 1, the runner (2026-12-22): threads and a channel, no async runtime. Timeout (60 s default), cancel token, 64 MiB cap, stdin, its
    own process group stopped with SIGTERM then SIGKILL after 2 s, a reader wait bounded to 1 s, `GitError` with stdout, exit code and
    reason. The refs read runs on a worker with "Reading" in the status line. One process. The repositories that were open are opened
    again at start (2026-12-23). It was one window per repository until
    2026-12-24: a window now holds several.
  - Step 2, the theme, before the log and graph (2026-12-22): the palette of the current theme is read from `colors.toml` with Omarchy's own
    cascade, turned into the libadwaita colour variables of one display wide CSS provider, and reloaded when `theme.generation` changes.
    The theme's mode forces libadwaita light or dark. Nothing existed to reuse (LINUX.md section 1c). The 16 terminal colours colour the
    graph lanes and later the diff, from step 3. The UI font stays the system one, monospace only for data (hashes, branch names, diff).
  - Step 3, status, log and graph rows with the lane layout (2026-12-22): ported (`parse_log`, `log_args`, `lane_layout`, `graph_rows`,
    badges, stashes, the status parse, the avatar key with its own SHA-256) and read by `read_graph`, which runs the log, the refs and
    the status on three threads. The window shows the first 100 commits with their refs and the uncommitted summary; the lanes are
    not drawn (L2). Compared with the VS Code extension's own code on 8 repositories and 5 filters.
    Git's messages are in the user's language, English only for a run that asks (decision 9).
  - Step 4, the repository watcher (2026-12-22): `RepoWatcher` calls back once after the repository has been quiet for 200 ms. It watches
    the work tree without the folders git ignores (taken from `git ls-files --others --ignored --directory`, checked again for each new
    folder, and again when a `.gitignore` or `info/exclude` changes), `.git` itself without its objects, the refs below it, and
    `rebase-merge` and `rebase-apply` when they appear. A linked work tree also watches the common git folder, and a git folder outside
    the work tree is found by `rev-parse`. Reads do not count: access events are dropped and git reads with `GIT_OPTIONAL_LOCKS=0`. A lost
    event queue or a failed watch counts as a change. At most 20,000 folders are watched, the git folder first; past that the status
    line says "some folders are not watched". The window reads the repository again on a worker, shows the result only when it differs,
    and keeps the scroll position.
  - More parity tests against the extensions (the commit detail, the diff) as those parts are ported.
- **L2, the window.** Done in steps, in this order (the order is mine, his call):
  - Step 1, the graph table (2026-12-22): a header and a `GtkListView` of rows, each with its lanes and node drawn with `GtkSnapshot`
    (`gsk::PathBuilder` strokes, so GTK 4.14 or newer), the subject with its badges, the avatar, author, hash and age, and the
    uncommitted row first. The geometry is `atlas_core::lane_paths`, ported from the Swift `LaneGeometry` and compared with the
    extension's `rowPaths`. Lane colours are the theme's terminal blue, magenta, cyan, yellow, red and green, pulled towards the
    foreground when they are too close to the background. The table is at most 1100 px wide and centred. A refresh replaces only the
    rows that differ. The branch, remote and tag lists that the window showed under the commits are gone until step 2.
  - Step 2, the sidebar (2026-12-22): branches (the current one first, with ahead and behind and "merged"), remotes with their
    branches nested, tags (closed at first) and stashes, each section folding. Pressing a row selects and scrolls to its commit,
    reading older pages when it is not loaded (up to 5 pages of 500, then a note says it is not among the commits loaded). A right click
    on a branch offers "Focus the graph on this branch": its own commits stay at full strength, the other rows fade to 0.32 and the
    other lanes to 0.22, a bar under the table says "Focused on x, n of m commits at full strength" with "Clear focus", and Esc clears
    it. The focus logic is `atlas_core::focus` (the Swift `branch-focus.swift`, compared with the extension's `focus.ts`). The focus
    survives refreshes and ends when its branch is gone. "Show more commits" ends the list when there is more history and reads 500
    more; later refreshes keep the number loaded. Under 860 px the sidebar leaves the side and opens over the graph from the header button.
    Not in this step: hiding a branch from the graph, pinning, drag and drop (the macOS sidebar has them).
  - Step 3, Changes and the diff view (read only; done 2026-12-22). Scope, as I read the macOS app: a Git section at the top of the sidebar (Graph and
    Changes with its count; the uncommitted row of the graph opens Changes), the Changes page with its four groups (Conflicts, Staged,
    Changes, Untracked) as a folder tree that folds, or a flat list, each file with its status letter, name, folder and line counts, and
    a diff panel under the page that the user drags taller or shorter: a header (status, name, where the two sides come from, line
    counts, inline or side by side, copy the path, close), the hunks, and the working tree side of a file that is untracked or in conflict.
    The panel follows its file across refreshes, also when a stage moves it to another group. Core: `FileChange` with line counts
    (numstat), the diff parser, the side by side pairing, the diff reader and the file tree, each compared with the extension's own
    code. Not in this step: stage and unstage (write actions, L5), the commit box (step 4), the diff of a commit's files and Compare
    (they need the commit details), opening the file in an editor, settings for the layout and colours.
    As built: the diff text wraps instead of scrolling sideways, as the macOS panel does; the panel starts 320 px tall and is dragged
    between 160 px and what leaves the list 200 px; the tree/list choice, the folded groups and folders and the layout of the diff
    are kept while the window lives, not between runs; an untracked or conflicted file is read from the working tree, and a link or a
    pipe there is not followed or opened (the macOS reader opens whatever is there).
  - Step 4, the commit box (done 2026-12-22). Scope, as I read the macOS app: a bar under the Changes list (the macOS floating card is
    its docked form, which is the only one here) with the message field, "Committing to main", an Amend checkbox with the short hash of
    HEAD (ticking it fills an empty field with the old message), and "Commit N staged" or "Amend commit" (Ctrl+Enter); a failure note
    with what git or a hook printed; while a merge, rebase, cherry-pick or revert is stopped, a note takes the place of the box. Core:
    `stage`, `unstage` and `commit` with the same refusals as macOS ("Enter a commit message.", "Nothing is staged. Stage some changes
    first."), and the operation in progress with the rebase progress, which the Linux status did not have yet (compared with the
    extension's `readStatus`). **Moved here from L5, my decision:** stage and unstage (a button on a row, "Stage all" and "Unstage
    all" on a group header, S and U on the list), because the box cannot be used without them. Paths go to git literally and on
    stdin, so a name with `*` or `[` stages one file, and a long list cannot exceed the argument limit. Not in this step: the Copilot
    button, continuing or aborting an operation, discarding changes, the fetch, pull and push toolbar, stage buttons on folders.
    As built: the button of a row shows under the pointer and on the selected row; "Commit" says "Commit N staged" from one staged file
    on, and plain "Commit" with none (the macOS text reads "Commit 0 staged"); whether anything is staged is read from the exit code
    of `git diff --cached --quiet` (1 means staged), where the Swift code takes any failure for "staged"; stage, unstage and commit run
    one after another, a press during a run waits its turn; the field empties after a commit unless more was typed meanwhile; the
    amend message is read raw (`git log -1 --format=%B`), so a subject on two lines is kept as written; closing the window stops a
    commit that is running (git commits or does not, nothing in between).
  - Step 6, commit details (done 2026-12-23; the order is mine, his call). Scope, as I read the macOS app and the extension: a
    commit is selected in the graph (the head commit until another is picked, and again when a picked one leaves the graph) and a
    column on the right of the graph shows it: the subject, the author with avatar and the date as "Tue, 15 Dec 2026, 16:25" (fixed
    English names, as macOS writes them, not the locale's), the body, the short hash and the parents, then "N files changed" with the
    files as a tree or a list. The column is 280 to 460 px wide, folds into an overlay on a narrow window, and has a header button
    that remembers its state (on by default, as macOS). A file opens its diff against the first parent (the empty tree for a root
    commit, so the Swift `emptyTree` is ported too) in the same panel the Changes page uses, under the graph. Core: `parse_detail`,
    `parse_name_status`, `read_commit` (the two diffs run side by side, as macOS does with `async let`) and a `Commit` variant of
    `DiffTarget`, so `group()` becomes optional. Checked against the extension's `readCommit` and diff on fixtures. Not in this step:
    the hover card, Compare, search, and anything on a context menu.
  - Not scheduled yet, in no milestone below: Compare, hiding and pinning branches, opening a file in an editor, the hover card.
    Settings are added as the plan reaches what they control. The macOS look (capsules, spacing, row
    styling) was to wait for his PNGs; since 2026-12-23 the macOS code and the Gittree site (gittree.app) are the reference instead, his
    decision, and Liquid Glass has no GTK counterpart: the nearest is flat translucent shapes with the same sizes.
  - Step 5, the macOS look. Pass 1 is done (2026-12-22): the status line (name, branch with its
    arrows in green and amber, an operation in amber, the changes, the age of the last fetch; the name and the age go below 820 px,
    and the age is worded again every 30 s); badges at radius 5, weight 600, 18 px high (they were 20) and a remote border at 0.55 of
    the text colour (the old rule nested `currentColor` and drew about 0.25); "N changes" as a dashed badge on the uncommitted row;
    the selected row at accent 0.28 with its 2 px bar (macOS draws the bar in `graph-row.swift` and `change-group.swift`; an earlier
    version of this paragraph said it did not, which was wrong); hover, chips, the commit field and the strength of diff lines per
    scheme in `theme/tones.rs`; sidebar section titles in sentence case and the secondary colour (drawn by the system on macOS, so
    this one is from the style of the list, not from code); and the colours of `Theme.swift` and `DiffColors.swift` under the Omarchy
    sheet in `theme/defaults.rs`, for a window without an Omarchy theme. Pass 2, started 2026-12-22: the icons are done (branch, cloud, tag, archive and
    changes, drawn for the app as symbolic SVGs, bundled in the binary with `glib-compile-resources` from `build.rs`, and used on the
    badges, the Graph and Changes rows and the sidebar rows; the current branch's icon is in the accent colour; the "merged" note takes
    the theme's magenta). Badge names stay monospace, by his rule, where the Swift code uses a proportional semibold font. Gravatar
    avatars and the Settings window are done (2026-12-23). The diff
    colour pickers he asked for are done too (2026-12-23). Left: the type scale
    (12.5, 11.5 and 11.5 mono against the system size, which he wants kept). Not possible or not wanted: Liquid Glass, the
    fixed blue accent where an Omarchy theme gives one. Later: hover cards (the commit details they need exist since step 6), the eye icon to hide a
    branch (hiding is not built).
- **L3, GitHub.** Client, Secret Service token store, pull request lists and inbox with the same polling rules as macOS (ETag,
  `x-poll-interval`), device flow and the SSO action. One host signed in at a time, as on macOS. Split into steps (2026-12-23), each
  checked against the macOS app's stand-in server (`apps/macos/tools/mock-github.mts`) and the extension's code, with no call to GitHub
  itself until he has signed in and said so:
  1. The client and the pull request fetch, in `atlas-github`, with the libsoup transport in `atlas-gtk`. No UI. Done 2026-12-23.
  2. The token store (Secret Service, through libsecret) and the sign-in: a pasted token and a host, one host at a time. Done 2026-12-23.
     The account is in a dialog from the main menu ("GitHub account"), not in the status line: the macOS app shows it in a menu in the
     toolbar of the pull request and inbox pages, which come in steps 3 and 4, and the account menu goes there then.
  3. The pull requests page: the sections (mine, review, waiting, drafts, no updates for 30 days), repository labels and remote slugs,
     the filter bar, polling every 5 minutes (a setting). Done 2026-12-23. It was first a window of its own,
     opened from the main menu, because the process holds one copy of the pull requests and a repository window is one of many. That was
     wrong: the macOS app has one window whose sidebar lists the four lists and the inbox above the repositories, and the user asked for
     the same. Since 2026-12-23 the lists and the inbox are rows of the sidebar of every repository window (and of the window that asks
     for a repository), with their counts, and the page is a page of that window; each window holds its own page and the models stay
     one for the process. The account menu of the macOS toolbar is the existing main menu (GitHub account, Settings) and a Refresh button.
  4. The inbox: polling every 60 seconds (a setting) with the ETag and the `x-poll-interval` floor; read, done and mute; the attention count.
     Done 2026-12-23. Scope, as I read the macOS app: the same window as the pull requests, with an "Inbox" entry under the four lists that
     carries the unread count. Its page has three tabs (Unread, All, Participating), Reason and Repository menus, a search, "Mark all
     done" for what the tab shows, and a table (unread dot, type icon, repository, subject, reason, age); the All tab is grouped by day
     (Today, Yesterday, This week, Older) and the groups fold. A thread is opened (it is marked read at once and put back if GitHub
     refuses), marked done (removed at once, put back if GitHub refuses), muted (ignored, then done), copied as a link, or narrowed to
     its repository: from the right-button menu, and also from buttons and keys on the selected row, since the menu is mouse only. The
     notifications are read every 60 s by default (Settings: 1, 2, 5 or 10 minutes) and never faster than the `x-poll-interval` GitHub
     sends; the first page carries the ETag, so an inbox that did not change is a 304 and costs no rate limit; six pages of 50 at most.
     A failed read keeps the list and says so in the status line. The inbox status line is unread, notifications, review requested, CI
     failures, then the age. The attention count (my pull requests that need me and the review requests, plus the unread threads that are
     not about one of those) is computed from both models, ready for the surfaces of L4. Not in this step: the inspector and the
     "Merged" or "Closed" wording of a state change (both need the pull request detail, step 5), and desktop notifications and the badge
     (L4). Added in the run, because the list swallows the arrow keys: Alt+U, Alt+A and Alt+P for the tabs, Ctrl+F for the filter
     field (also on the pull request lists), Ctrl+1 and Ctrl+2 for the first pull request list and the inbox, as in the macOS Go menu. Where the three sources differ, the macOS app is followed and the difference recorded: the extension also counts a thread
     subscribed by hand ("manual") as watching, not participating, and groups by day in five groups (it has "Earlier this week" and
     "Earlier this month"); it also fetches the list without the ETag.
  5. The pull request detail, the conversation, the SSO action and the device flow. Split into four parts (2026-12-23), each done and
     reported before the next:
     - 5.1 The detail and the inspector. What GitHub says about the selected pull request: the reviewers still waited for, each check
       with its time, the files with their line counts, the branch, the review and merge state. Read when it is selected (GraphQL, the
       files in pages of 100, five pages at most), shown in a column at the right of the pull request table and of the inbox (the inbox
       adds the reason, and shows "Merged" or "Closed" when the detail says so; its Done and Mute stay under its table, where they have
       keys). Buttons: Open on GitHub, Show in Graph, Copy Link. The extension also reads the reviewers who already answered; macOS does
       not, and macOS is followed. Done 2026-12-23.
     - 5.2 The conversation under the table: the description, the comments, the reviews and their threads as GitHub renders them
       (`bodyHTML`), and the merge box. Drawn as GTK widgets from a parsed tree (the html5ever crate, his decision of 2026-12-23, with a
       tree sink of my own): each text is read into blocks on the worker, nothing is loaded from the web, an image shows as a
       bracketed name with a link, and only https addresses are followed. The panel sits under the table of the pull requests and of
       the inbox, opens when a pull request is selected (as on macOS), and has a header button, a refresh button and a close button;
       Escape closes it. Done 2026-12-23.
     - 5.3 A file of the pull request opened in the diff panel (the REST patches, up to five pages of 100). The panel under the table
       shows the patch in place of the conversation, with a "Conversation" button to go back. Done 2026-12-23.
     - 5.4 The SSO action in the note and the main menu, and the device flow (an OAuth app client ID in Settings, as on macOS; the button
       appears only when one is set; the stand-in server answers the flow, so it is tested without an ID). Done 2026-12-23.
- **L4, the Omarchy surface.** The Quickshell plugin and its feed, notifications. (Theme following moved to L1 step 2.) Split into
  steps (2026-12-23), each verified before the next. Read on this machine first: the `quickshell` process owns both
  `org.freedesktop.Notifications` and the tray names; its notification daemon lists `actions`, `body`, `body-markup`,
  `body-hyperlinks` and `persistence` as capabilities (so a notice can carry buttons, and a title must be escaped before it goes into a
  body); Omarchy's own plugins take data from outside as JSON files under `~/.local/state/omarchy/<name>/` that a `FileView` watches
  (the agents plugin does), which is also how the macOS widgets read the snapshot the app writes; `omarchy plugin validate` and
  `omarchy agent look plugin` check a plugin without touching the running bar. The app quits when its last window closes, so with no
  window nothing polls; that is step 2.
  1. The feed. The app writes `feed.json` in its state folder (`$XDG_STATE_HOME/git-atlas/`, else `~/.local/state/git-atlas/`), the
     file the plugin will watch. The format is the macOS `WidgetSnapshot` (version 1, the same key names, sorted): `generatedAt`
     (ISO 8601), `signedIn`, `login`, `needs` (total, reviews, failing, changesRequested), `pulls` (8 at most: the review requests
     first, then mine and the drafts), `inbox` (unread, reviewRequested, ciFailures), `threads` (the 6 newest unread), `repos` (name,
     path, branch, ahead, behind, changes, staged, headHash, headSubject, fetchedAt, operation, step, total, conflicts, prNumber,
     prChecks, prReview), plus `running`, which macOS has no need of. Left out on purpose: the graph rows and lane count (nothing on
     the shell draws a graph) and the pending checks with their rows (they need the detail of each pull request, read only when one is
     selected). The count is the existing `summarize_attention`, the order and the caps are `makeSnapshot`'s. The file is written
     atomically (a temporary file in the same folder, then a rename), with mode 0600 since it holds pull request titles and repository
     paths, and never a token. A write happens when the content changed (the time aside), at most once a second, and every 60 seconds
     as a heartbeat, so that a reader can tell an app that is quiet from one that is gone (older than 3 minutes); a normal quit writes
     `running: false` at the end. Checked against `snapshot-tests.swift` (the same fixtures, the same expected numbers) and by
     reading the file in a headless sway against the stand-in server. Done 2026-12-23.
  2. Background mode: the app keeps running when its last window closes, and starts at login. Two rows in General, both off at first
     (his decision, 2026-12-23): "Keep running when the last window closes" (`keep_running` under `[general]`) and "Open at login",
     which is the file `~/.config/autostart/dev.gitatlas.GitAtlas.desktop` itself (the row reads it, so a file removed or disabled by
     hand shows as off) with `Exec=<this program> --background`. `--background` opens no window and restores nothing, the app stays up
     until Quit or until a window has come and gone (then the setting decides), and a second `--background` while it runs does
     nothing. Quit (Ctrl+Q, the menu, `gapplication action dev.gitatlas.GitAtlas quit`) ends the app even when held, and SIGTERM, SIGINT
     and SIGHUP do the same, once: a login session ends with SIGTERM, and the feed then says `running: false`. A closed window leaves the
     registry, so a repository opened again gets a new window. Done 2026-12-23.
  3. The notices (done 2026-12-23): the notices of `notification-plan.swift` through GLib's notification, which the shell's
     daemon takes with its buttons; skipped when a window of the app has the focus; a click opens the pull request or the repository in
     the running app. Scope, as I read the macOS app: four are sent. A merge, rebase, cherry-pick or revert that stops with files in
     conflict (urgent, with "Open in VS Code" and "Show in graph", never an abort or a continue); a review asked of him; checks turning
     failing on a pull request of his; a pull request of his that left the open list and was merged. The fifth, "push finished", has its
     text and a test in the Kit but nothing in the macOS app raises it (`pushFinished` is built nowhere outside the plan and its test; the
     push tracker only makes the pull requests be read faster for two minutes), so its text is ported here and its trigger is not built.
     His call whether it should be. Core, in `atlas-github` (18 tests in the two modules, the macOS cases ported, and 2 for `scope_of` and `watched`): `notice_events` (the pull request
     tracker, where the first load only remembers, and the operation tracker, which announces an operation when it stops with a conflict
     and not when the repository was first seen with one) and `notice_plan` (texts, levels, targets; a target travels as `kind|value` in
     the parameter of an action and an unknown kind is refused). App, in `atlas-gtk`: the pull request models and the status reads of the
     open repositories feed the trackers; a notice is a `gio::Notification` (urgent, normal, low for the three levels) whose default
     action and buttons are application actions carrying the target; a click shows the repository window at the Changes or the graph, the
     pull requests page with that pull request locked, `code <folder>` for the editor, or the link. One row, "Send notifications", in a
     new Notifications pane, on at first as on macOS (his call, since the 4.2 rows were off at first). Not built: "Quiet for 1 hour", the
     push notice and the `gitatlas://` link (the link is built since, item 14).
  4. The Quickshell plugin, a notch-like bar widget (scope written 2026-12-24 after his request for live activities and a notch;
     built the same day). Read for it: the plugin kit (a `bar-widget` plugin is a manifest and a `BarWidget.qml` with a `WidgetButton`; a
     card is a `PopupCard`, or a `KeyboardPanel` when it needs the keyboard; the clock, network and tailscale panels use a `TextField`
     inside a `KeyboardPanel`, so a commit box fits; a file is read with a `FileView` that watches changes, as the weather plugin does),
     the bar here (top, 22 px reserved, glassy; `centerEnd` holds elsewhen, weather, media and system-update), the theme (Interstellar:
     amber accent, popups take the accent as their border, the compositor rounds 6 px with 2 px borders, Roboto) and the macOS notch
     (activities on two flanks; the open view with a repository chip, a status line, an activity strip, four tabs and a footer of keys;
     the commit box beside the changes). The device tree names a 2020 MacBook Air, which has no camera cutout (from the model, not
     measured); the shell has notch support for panels that do, so the widget lives in the bar and draws no shape of its own.
     The pieces, each of which works alone:
     a. In `atlas-github`: the Activity model and its builders ported from `activity.swift` (operation, push, checks, merged, review
        requested; the compact pair, urgency, how long a toast lasts) with the macOS cases as tests, and an `activities` key added to the
        feed (an added key, so the macOS snapshot stays a subset and a reader that does not know it ignores it). The push needs the process
        list macOS reads (`push-processes.swift`), so it comes last of the five.
     b. The plugin in this repository (`shell/`), read only at first. Collapsed: the glyph and the attention count at rest; the urgent
        activity's symbol and count with a title that scrolls while it is longer than its slot; the second activity's symbol on the other
        side; dim while the app is not running. Opened: the header, the status line, the activity strip and the Pulls and Inbox tabs, all
        from the feed. A click on a row asks the running app through `gapplication action ... notice`, the targets the notices already use.
     c. The tabs that need more than the feed holds: Changes (the file list, stage, unstage), Graph (the rows) and the commit box. They
        need file names and commit subjects in the feed, or a way to ask the app and get an answer, and new application actions (stage,
        unstage, commit with a message). A message and a path would go through `Util.execArgv`, which uses no shell, and the action
        would parse a GVariant string; that is to be tested with quotes, newlines and `%`.
     d. The macOS Notch settings that apply here: where activities show, and the options menu.
     Decided by him on 2026-12-24: the id and its namespace were left to me (`anoerak.git-atlas`, the folder name the kit asks for),
     the place on the bar too (`centerEnd`, first slot, beside the clock where the media and weather widgets are), the feed may carry
     file names and commit subjects (capped, in a file only he can read), `DBusActivatable` goes in the launcher entry, and the order of
     the pieces is a, b, c, d. He asked for all of it in one go and for the commits at the end. Rust formatting is not part of this: see
     item 22.
  5. After the first run of 4.4 on his bar (2026-12-24; done the same day): the card's Graph tab
     with the lanes and one branch label per row; the count in the dot centred; the pull requests read every 20 seconds while one of
     his has checks running and for ten minutes after a push (it was every 300 seconds); the plugin installed by `tools/install-user.sh`
     and put on the bar the first time; a tray icon with no D-Bus crate (`gio` does the protocol); Settings, Notifications chooses the
     bar widget, the tray icon and the system notifications, each on its own; the CI Linux job told to install `libsoup-3.0-dev` and
     `libsecret-1-dev`; and the Plasma 6 widget and the GNOME Shell extension for Fedora and Bazzite, which read the same feed.
- **L5, write actions** as on macOS: branches, merge, rebase, release notes, where did this go, continuing and aborting an operation;
  Copilot commit messages through the `copilot` command line tool. (Stage, unstage and commit were done in L2 step 4.)
- **L6, packaging.** A `PKGBUILD` for Arch (binary and source variants), an RPM and a Flatpak for Fedora, the same icon set as macOS in
  hicolor sizes, a metainfo file. Built on 2026-12-25 (the sixth batch, at the end of this file) except the Flatpak, which was decided
  against, and with one `PKGBUILD` that builds the checkout instead of two variants (there is no release to download).

## Not decided or not verified

- What `design/research/LINUX.md` section 1b lists as still open: what the theme hook receives, whether a theme switch changes gsettings, the
  plugin interface (placement, talking to an outside process), whether the keyring is unlocked at login. The rest was read on his machine.
- Verified on his machine: the Omarchy launcher lists and starts an app installed in `~/.local/share/applications`.
- The window was seen on Hyprland on 2026-12-22. The error state, a repository with tags or ahead and behind, the dock
  icon and the launcher itself were not.
- Theme following is done on the palette and the mode (L1 step 2). Not done: the macOS look itself (tokens, sizes, the status capsule), which
  takes its reference from the macOS code and the Gittree site (his decision of 2026-12-23, in place of the PNGs of the graph window, the
  pull request window and Settings). A theme switch changes gsettings in a detached retint that
  runs after the screen has changed, which is why the window takes light or dark from the theme file instead.
- The graph table has only been seen on headless sway with the cairo renderer. How GTK's GPU renderers draw the stroked paths on
  Hyprland is not known. Clicks and arrow keys on a row were not run (sway had no input devices): the selected row was seen through a
  debug hook, `GITATLAS_SELECT=<hash prefix>`, in debug builds only. The sidebar, focus, Esc, "Show more commits" and reveal were run
  through the real widgets with emitted signals, not through input.
- The macOS padding of the lane column is 6 and the extension's is 8, although the Swift comment says "same numbers". The table follows
  macOS. The badges carry icons (L2 step 5, pass 2) and the avatars show the Gravatar picture over the initials.
- The Changes page and the diff panel were seen on headless sway (cairo) and on Hyprland (default renderer). My own clicks, arrow keys, Enter and Esc were not run anywhere: `wtype` keys did not reach the window on
  sway (two captures after Tab differ by no pixel), and on Hyprland he was using it. Open on Hyprland: the highlighted row sometimes
  differs from the open file. Dragging the panel's handle was not run either.
- The CSS variables the stylesheet reads need libadwaita 1.6 or newer, which defines them. The README names GTK 4.14 as the minimum for
  the path drawing; the theme following and the colours of Changes already read `var(--accent-bg-color)`, so the real minimum is higher
  than the README says. Not checked on a machine with an older libadwaita. The cheat sheet raised
  the minimum to libadwaita 1.8, where `AdwShortcutsDialog` starts; the Fedora step has to check that its release has it.
- The commit box and the stage buttons were seen on headless sway only (cairo), through a throwaway hook that emitted `clicked` on the
  buttons and called the handlers of S, U and Ctrl+Enter. No real key press or pointer click reached them, so the key controllers
  themselves are untested (gtk4-rs 0.11 has no `test_widget_send_key`), and nothing was seen on Hyprland. `--pathspec-from-file` with
  `add` and `reset` works with git 2.56 here; the oldest git that has it for both was not checked (I believe 2.26).
- The refresh on Hyprland: not run. Ages in the window ("1 min") only move when a refresh changes something, they do not tick by themselves.
  A refresh reads as many commits as are loaded (100, plus 500 for every "Show more commits").
- Whether a second start brings an existing window forward on Hyprland: not run. `misc:focus_on_activate` is true there, and sway did not
  move focus without an activation token.

## Against the macOS app (2026-12-23)

How it was made: the folders of `apps/macos/App/GitAtlas`, the menu commands in `GitAtlasApp.swift`, every label of the context menus and
of the settings rows, and the first comment of the files whose purpose I could not tell from the name, read against this plan and the
Linux code. The macOS app was not run, so what a control does beyond its label is as the code says. This list is for him to assess; nothing
in it is scheduled until he says so.

**Done on Linux:** the graph with lanes and branch focus, the sidebar refs, Changes with stage, unstage, commit and amend, the diff with its
colour pickers, the commit details, the theme, Gravatar, part of Settings, the sign-in, the four pull request lists, the inbox, the
inspector, the conversation and a file of a pull request, Go to the lists (Ctrl+1) and the inbox (Ctrl+2), and now the open repositories
restored at start, and Fetch, Pull and Push.

**In the plan, not built:** L4 (the feed is built; background mode, the notices, the
Quickshell plugin and the tray icon are not); L5 (branches, merge, rebase, release notes, where did this go, continuing or aborting an operation, the Copilot message);
L6 (packaging).

**In no milestone** (each is in the macOS app):

1. **Fetch, Pull, Push.** Built on 2026-12-24: the buttons with the counts, the keys, and the
   setting "Allow force push (with lease)". Not built: the Git menu entries, because Linux has no menu bar.
2. **Undo and Reflog, and Branch Health.** Built on 2026-12-24: two
   dialogs from the main menu of the window, `win.undo-reflog` and `win.branch-health`. Linux has no Tools menu on the graph and macOS
   gives these two entries no key, so they have none here either.
3. **The commit menu.** 22 entries on macOS. Built on 2026-12-24: checkout
   detached, create branch or tag, select for compare and compare with, merge, cherry-pick, revert, reset soft, mixed and hard, copy the
   hash and the subject, open on the remote. Not built: cherry-pick onto another branch, move the branch here, rebase and interactive
   rebase, where did this go.
4. **The menu of a badge** (branch, remote branch, tag, stash): checkout three ways, rename, delete a branch, a remote branch or a tag,
   push a tag, apply, pop or drop a stash, copy the name, release notes since here, compare, focus. Built on 2026-12-24 for branches,
   remote branches and tags: checkout (a remote branch as a local one, a tag detached), merge, delete a branch or a tag, compare with
   the checked out branch, focus, copy the name. The menu of a stash (apply, pop, drop, copy the name) was built on 2026-12-24 on the
   sidebar rows. Rename, delete a remote branch and push a tag were built on
   2026-12-24 on the sidebar rows. Not built: release notes,
   and any menu on the badges of the graph (a badge has no menu here, so these entries are on the sidebar rows only).
5. **Compare.** Built on 2026-12-24 (Ctrl+5): two refs, the commits on each side, the files as a tree or a list with their diff, a swap,
   three modes and the merge banner.
6. **Search.** Built on 2026-12-24 (Ctrl+6): five kinds, case and regular expression switches, author, path and date filters, a
   list of hits with "Show in Graph" and "Copy Hash". See the same section.
7. **Pins and hidden branches.** Commits set aside with a note (key P, in the app's settings and never in git), and the eye on a branch.
   Built on 2026-12-24. The mark on a pinned commit in the list (a pin
   with the tooltip "Pinned") was added on 2026-12-25.
8. **View options of the graph.** Collapse plain commits, fold runs of N or more, date headings, and the Branches menu ("All branches"
   or one). Built on 2026-12-24 (same section), with Remote branches, Tags, Stashes and First-parent only in the same menu and in
   Settings, Git.
9. **Hover cards** with their delay setting. **Built 2026-12-25**. A card rises on a commit
   row of the graph and on a branch or remote branch row of the side panel after the pointer has rested for the delay (Settings, Git: a
   switch and "Card delay", 100 to 2000 ms, 500 by default); tags have none, as on macOS. The reading is in the core (`hover_cards.rs`
   and `hover_card_text.rs`, 8 unit tests and 3 on real repositories). **Dragging a branch label onto a commit** was built the same
   day and removed on his word ("not working and not required, remove any code about it"): nothing of it is left, and "Move Branch
   Here" in the menu of a commit stays the way to move a branch. On 2026-12-30 this became the decision for the whole project: the drag
   is dropped on Linux for good, the macOS app is to lose it too, and only the VS Code extension keeps it (`FEATURES.md` has the row).
10. **Discard changes** (built on 2026-12-24 for a file and for the Changes group, see the section named above; for a folder on
    2026-12-25), stage buttons on folders (2026-12-25), and the **assistant**: the Write button of the commit box and of the new pull
    request form, with "Ask before sending", the provider (Claude, OpenAI, Gemini or Copilot through their own command line tools, or
    "Other", a command the user types), a model and a tool path for each tool. Built 2026-12-25; the providers were widened the same
    day (he asked for all of them by name: naming one vendor and not the others was the worse choice).
11. **Repositories in one place.** macOS lists every repository in its sidebar with its change count, "Remove from Git Atlas", "Open
    Repository" at the foot and "scan a folder" (three levels). Linux has a window for each and the restore; there is no way to see or
    switch between the repositories that are open except the compositor. He asked on 2026-12-23 to open several repositories in the same
    window, as macOS does. What is true in the code: `Ui` is "one repository window" (`window.rs`, 372 lines) and holds the
    `adw::ApplicationWindow` together with the pages of one repository; `Registry` maps a repository folder to a window; `open` shows a
    repository in the window that has it, else in an empty window, else in a new one; the pull request and inbox models are shared by the
    process, and the pull requests and the inbox are pages of each window. So the work is to split the window from the view of one
    repository (a sidebar list as on macOS, or tabs), with the reader and watcher of a repository bound to its view and not to the window,
    and to give the keys, the status line, the restore (it stores one folder per window) and the notice clicks a meaning for a window
    that holds several. **Built 2026-12-24**. On 2026-12-25 "Scan a Folder
    for Repositories…" in the main menu (three levels, `find_repositories`, with its tests) and the Delete key on a repository row (it asks first, as the
    menu does) were added.
12. **Go to Compare** (macOS Command 5) and **Open a repository** (Command O). Go to the lists, the inbox, the graph and the changes exist
    here (Ctrl+1 to Ctrl+4), and since the Compare and Search pages Ctrl+5 and Ctrl+6; Open a repository is Ctrl+O (read in
    `shortcuts.rs`, 2026-12-25).
13. **The Welcome guide**, a first-run tour that opens again from the main menu. Asked for by him, 2026-12-23: the tour mentions the
    cheat sheet (Ctrl+?), as Settings does since the cheat sheet was built. Built 2026-12-25:
    six steps (hello, open a repository, the graph pages, pull requests and inbox, the widget and tray and the look, the keyboard), each
    with one button that goes there, as the macOS guide's six. Changed 2026-12-25 after the user saw the edges of the neighbouring pages
    at the sides of the dialog: not reproduced here (1280 by 800 at scale 1, dark), so the cause is not proven. The carousel was replaced by a `gtk::Stack` with a slide between pages, which shows one page at rest whatever the size of
    the dialog or the screen, each page in a clamp of 430 pixels, with dots drawn as boxes. Settings, General has a Welcome guide group:
    the switch "Show it at the next start" (the `guide_seen` flag turned round) and a Show button. Only the first start marks the guide
    as seen; one opened by hand, from the menu or from Settings, does not.
14. **`gitatlas://` links** that widgets, controls and the Live Activity use to open a repository or a pull request. The Linux
    counterpart is a URL scheme in the launcher entry. Built on 2026-12-24 with the seven routes of macOS. The widgets of step 4.4 and the Fedora and Bazzite ones can use them; the shell plugin of the Omarchy notch
    keeps calling the app's actions, which it did before.
15. **Settings the plan has no row for:** (open at login is built, step 4.2; whether to send notifications, step 4.3; the Notch pane with
    the live activities, step 4.4) a menu bar item, the layout of the widget, hiding it until something needs him, and the Appearance choice. The read only Shortcuts pane is built as
    the cheat sheet, a dialog and not a pane.
16. **The notch, Live Activities, the menu bar item, the widgets' snapshot and the notification engine** (four of the five notices are built, step 4.3). L4 is one line
    for the Quickshell plugin and notifications; what the plugin shows (the notch has five tabs, among them the commit box) is not decided. The widgets' snapshot exists since
    L4 step 4.1, as the feed. Where it stands, read on 2026-12-23. macOS has five kinds of activity (an operation, a push, checks, a
    merge, a review request), shown on the notch (flanks, strip, card) or in the menu bar, as its setting "activities in" says, and the
    notch has tabs for the graph, the changes, the pull requests, the inbox and a commit box. Linux has the feed (the counts and the
    lists, 4.1), the notices (a stop, a review, failing checks, a merge, 4.3) and background mode (4.2); nothing shows an activity
    while it runs, and nothing shows the counts yet. What each piece becomes here, to put to him at 4.4 with the contents decided
    then: the menu bar item is a bar widget with the count, urgent when something needs him, and a card of what needs him, read from
    the feed (4.4; the Omarchy shell has the bar), and a tray icon where the shell is not Omarchy's (4.5, a D-Bus crate, his OK first);
    the notch's tabs are not drawn, the card reads the feed and each row opens the app; Live Activities as cards that update while
    something runs (a rebase at step 2 of 4, a push in progress, checks pending) need the feed to carry what is running, which it does
    not (it has the counts and the lists), and the commit box in the card needs a way to send a command to the running app, which does
    not exist (item 14 is the nearest). Costs and what each gives are to be put to him before any of it is built. He asked on 2026-12-23 for a Linux version of Live
    Activities and for a notch built as a bar widget like the Omarchy ones: text that moves and activity icons in the bar, opening into
    a card with the notch's tabs and options. What is true, read on 2026-12-23: the Omarchy media widget is a QML `BarWidget` of 333 lines
    (a glyph, a clipped title that scrolls while a track plays, a card that opens on a click), weather and clock widgets exist as
    `BarWidget.qml` files of the same kind (listed, not read), and the Agents plugin is a `Panel.qml` of 4083 lines from the same kit.
    So a widget with live text, icons and a card is the kind of thing that kit builds. Not checked: whether a card can hold what the
    notch holds (a commit box with a text field, lists with menus, tabs) in the shell's `PopupCard` or `KeyboardPanel`. It also needs a way
    to send a command to the running app: `gapplication action` reaches the app's actions (it quit the app in 4.2), and a command with
    text in it, such as a commit message, would be a new action. This reopened step 4.4, which he decided on 2026-12-24 and which is built: the widget is a plugin of the Omarchy shell in `shell/`,
    its card has the notch's four tabs, the commit box and an options menu, and a command with text goes in as one argument of
    `gapplication action` that the app parses as a GVariant string.
17. **Other hosts: GitLab, Bitbucket, Gitea, Codeberg, Sourcehut.** Asked for by him, 2026-12-23 ("keep in mind that we will add"); he
    wrote GitBucket, which is another product, and confirmed on 2026-12-23 that he means Bitbucket. Neither the macOS app nor the extension
    has an account layer for another host, so this is new work on all three. Built 2026-12-25: the wording only. `atlas-github` has a `hosts` module that holds the name of the service that is signed in (GitHub for
    github.com, the host as typed for an Enterprise host, the brand for gitlab.com, codeberg.org, bitbucket.org, gitea.com and
    `*.sr.ht`), set from the host in Settings when the app starts and when it changes. About 60 strings in both crates use it: the
    errors, the sign-in prompts, "Open on <host>", the sentences about a pull request the service does not know; the menu entry and the
    dialog and the group in Settings are now just "Account". What stays GitHub's on purpose: the instruction for registering an OAuth app
    (it names GitHub's own settings pages), the scope and single sign-on texts of the token, and every identifier in the code.
    **Not built: the sign-in for another host.** Nothing would use a token for a host the app cannot read pull requests from, and a
    token kept for no function is a secret held for nothing. The Secret Service keys a token by app and host, so a second host needs no
    change there. What the documentation says (read 2026-12-25 through a page reader, which is not a test against a real account):
    GitLab, `GET /api/v4/user` (the page shows its examples on `gitlab.example.com`; the gitlab.com form is inferred), the header
    `PRIVATE-TOKEN: <token>` or `Authorization: Bearer <token>`, the answer has `username`, a bad token is a 401, and the page names no
    scope for that request; Forgejo and Codeberg, the header `Authorization: token <token>` (a Bearer form is accepted too), the path
    `/api/v1/user` inferred from the examples, and neither the answer's field nor the status of a bad token stated; Sourcehut, a POST of
    `{"query": ...}` to `https://meta.sr.ht/query` with `Authorization: Bearer <token>`, a token from `meta.sr.ht/oauth2`, the query for
    the current user not shown on that page (`me` with `canonicalName` appears only in an example); Bitbucket Cloud, its pages came back
    empty, so nothing is known about it from this reading. Missing items must be read again, and the first sign-in tried with a real
    account, before the layer is written; the split described next stays the plan: what every host answers (who is signed in, the
    requests that need attention, the notifications, how a token is obtained) and one crate for each host, with the pull request words
    changing too (GitLab calls a pull request a merge request).
18. **Icon variants, chosen in Settings.** Built 2026-12-25. Asked for by him,
    2026-12-23: several icons so the app fits each interface and distribution, an Omarchy one for instance. Seven variants (Default,
    Omarchy, GNOME, Fedora, Bazzite, Windows, Mono) in `icon_variants/`, each with the same picture plus an amber dot for attention; the Omarchy one is drawn in
    the colours of the palette in use and drawn again when the theme changes. A choice writes `dev.gitatlas.GitAtlas.svg` and
    `dev.gitatlas.GitAtlas-attention.svg` into `~/.local/share/icons/hicolor/scalable/apps`, which the launcher entry, the window and the
    tray name, and which an icon theme reads before the system's folders, so a packaged install that cannot write under `/usr/share`
    can switch too. The Default writes nothing, and puts the original back over an earlier choice. The tray is told with NewIcon and
    NewAttentionIcon. Not verified: that the Quickshell bar, the Hyprland window rules and a tray host pick the new file up while they
    run (they were not looked at), and the tray's symbolic icon, which stays the one picture. His decision of 2026-12-23: the variants are
    made here, starting from the current icon; he approves them when he sees them (a preview sheet was sent 2026-12-25). Fedora,
    Bazzite and Windows were added on 2026-12-25 at the user's request: each is the same picture on a tile in the colours of that
    system. Fedora uses `#3c6eb4` and `#294172` and Bazzite the gradient `#0047ab` to `#8a2be2`, the colours of
    their logos as I know them (the source of each value was not recorded, so check them against the logo files before they are
    relied on); Windows a light tile with a thin edge and Fluent blues, from memory. They are not the logos of those systems.
19. **The Settings window in the macOS layout.** Built 2026-12-23. Asked for by him, 2026-12-23: easier to use and to find things in; high priority,
    in his words "quite important". Read in the macOS code on 2026-12-23: a window of 760 by 640 with a sidebar of panes 170 wide and the
    chosen pane beside it, and these panes:
    General (Appearance, show in the menu bar, hide it until something needs me, Gravatar pictures, open at login), Notch (display,
    what to do with no notch, open on hover or click, hover delay, Live Activities), Notifications (send notifications), Git (Diff,
    hover cards, commit messages with Copilot, pull and push), Accounts (the GitHub account, Refresh, sign in with the browser),
    Repositories (the open ones with Remove, Add Repository, Add a Folder of Repositories) and Shortcuts (the keys, read only).
    Linux had one `AdwPreferencesDialog` page with seven groups. Decided for Linux: a sidebar of my own, an `AdwNavigationSplitView` in an
    `AdwDialog`, because `AdwPreferencesDialog` has no sidebar (several pages give a switcher on top); it folds to one column under
    500 sp. A pane shows only when it has rows, so none is empty:
    - General: Gravatar pictures, and since step 4.2 Keep running when the last window closes and Open at login. The tray icon went to
      Notifications with the other places things show, in step 4.5; Appearance waits for item 20.
    - Git: Diff first, as on macOS, then Graph and Changes, which are Linux-only rows here because the graph has no toolbar yet (they
      move when item 8 is built). Hover cards (9), Copilot (10) and pull and push (1) join it.
    - Accounts: the account (the account dialog's own page, so there is one place that knows how to sign out; signed out, a row with
      "Sign in..." that opens that dialog), Refresh (the two intervals and "Local repositories: automatic"), sign in with the browser.
    - Shortcuts: the table of the cheat sheet, read only, from the same list, so the two cannot differ.
    - Notch (since 4.4): the master switch for the live activities and one switch for each of the five kinds, as the macOS pane has
      them; no display choice, no hover delay, because the bar widget opens on a click. The kinds grey out while the master switch is off
      and keep their choice. Since 2026-12-25 a preview is pinned above the switches while they scroll: the bar as the widget draws
      it, going through sample activities of the kinds that are on, with the tray icon and the system banner when those places are on
      (item 27).
    - Not shown yet: Repositories (item 11); Notifications has its pane since 4.3.
    The arrows in the sidebar switch the pane at once, as on macOS; the lock rule is for lists that open something. Not checked: the
    look under the Omarchy theme next to the macOS board, which I cannot see.
18. **Icon variants, chosen in Settings.** Asked for by him, 2026-12-23: several icons so the app fits each interface and distribution,
    an Omarchy one for instance. Read in the code: one icon, `data/dev.gitatlas.GitAtlas.svg`, installed by `tools/install-user.sh` under
    the app id in the user's icon folder, and named by the launcher entry. Not verified, and to be checked before anything is built: what
    the Quickshell bar and the Hyprland window rules show for a window (the launcher entry's icon, or the icon of the window), whether a
    change made while the app runs reaches them, and whether a packaged install, which cannot write under `/usr/share`, can switch at
    all. His decision of 2026-12-23: the variants are made here, starting from the current icon, to fit the different distributions and
    interfaces; he approves them when he sees them.
20. **Selectable looks, a template system.** Built 2026-12-25. Asked for by him,
    2026-12-23: if somebody wants Git Atlas to look like Gittree on Omarchy, that is an option to choose, and so are other styles for
    Bazzite, Fedora or GNOME. A look is a source for the palette (the Omarchy theme, the system's own greys, or a palette in the format
    of an Omarchy theme's `colors.toml`) and a stylesheet loaded above everything else, one for both appearances and one for each. It
    can change colours, sizes, radii, fonts and spacing, not the structure of a page, since the widgets are built in code. Built in
    (changed 2026-12-25 at the user's request, who asked for the Gittree look to go and for Omarchy to stay in place of macOS and
    Gittree): Automatic (the Omarchy theme, else the macOS app's colours), GNOME, Fedora, Bazzite, Windows, Catppuccin Mocha,
    Catppuccin Latte, Nord, Dracula and Gruvbox. A saved choice of the removed looks falls back to Automatic (tested). The desktop
    looks keep the system's light or dark and change the accent, the status colours, the header and some radii; a palette look decides
    light or dark itself, as an Omarchy theme does. The files in `crates/atlas-gtk/looks/` are the examples to copy. One's own: a folder in `~/.config/git-atlas/looks/` with a `look.css`, optionally `look-dark.css`,
    `look-light.css`, `colors.toml` and a `look.ini` with `name` and `about`; it is read again while the app runs when the folder
    changes. A file that is a link or larger than 256 KiB is not read. Where the colours come from: Fedora and Bazzite from their logo
    files; the radii of 4 and 8 pixels of the Windows look from Microsoft's Fluent geometry page, its greys and blues from memory;
    Catppuccin, Nord, Dracula and Gruvbox from memory of their published palettes. None was compared with the real system or
    palette on screen. GTK's own `prefers-color-scheme` rule does not follow the appearance
    libadwaita forces (checked), so a look uses `look-dark.css` instead.
21. **Context menus.** Asked about by him, 2026-12-23: no menu on a commit, a pull request, a change or an inbox notification. Read and
    run: the pull request rows and the inbox rows have one, with the entries the macOS app has (pull requests: Open on GitHub, Show in
    Graph where the repository is open, Copy Link, Copy Reference, Only This Repository, Only This Author; inbox: Open on GitHub, Done,
    Mute, Copy Link, Only This Repository). A right click opened both with a real pointer (`xdotool` through Xwayland, the app on its X11
    backend, 2026-12-23) and a left click locked the row. On Wayland no pointer could be injected here (the headless sway has no
    pointer device, and `wlrctl` and `ydotool` are not installed), so a right click on Hyprland has not been seen; if it does nothing
    there, that is a bug. On 2026-12-24 the Menu key and Shift+F10 were added for every
    menu, and the commit menu, the menus of branches and tags, the rows of Changes, and Compare and the search hits got theirs (see
    the section on the batch). The menu of a pinned commit in the sidebar (Edit Note, Unpin Commit) and the folding of the folders of
    the Changes tree exist. Discard Changes was added on 2026-12-24 to the file menu, and on 2026-12-25 to the folder rows.

22. **Rust formatting, later.** Asked for by him, 2026-12-24, and not for the branch that holds the shell widget. Order: merge the
    pull request that is open, finish and merge the Linux feature branch, then one small follow-up that adds
    `apps/linux/rustfmt.toml` (`max_width = 120`, `use_small_heuristics = "Max"`, close to how the code is written now), one commit that
    only reformats and is listed in `.git-blame-ignore-revs` so `git blame` skips it (the merged commit's id is added afterwards if the
    merge is a squash), and `cargo fmt --check` in the Linux CI job. Not run: formatting now would rewrite most of the Rust files
    (194 of 237 files, from the note he pasted), which is why it waits. Done in the working tree on 2026-12-25, at his word ("finish
    that"), in the sixth batch below; what is left is the commit and the id of the merged commit if the merge is a squash.
23. **Updates: nothing stale after an install (built, step 4.6) and an update button with settings (built 2026-12-29 as check and download; the app does not install).**
    Asked for by him, 2026-12-24, after the card on his bar kept the old look once the new plugin and app were installed. The first half
    is local and built. The second half, "an update button and a setting to download updates when
    they are detected and install them automatically", downloads and replaces code, so it is written down here and not started.
    Read: macOS has no updater (no Sparkle or appcast in `apps/macos`), the extension is updated by the Marketplace, and there is no
    release, tag or signed artifact for Linux yet (L6 is packaging). Read again 2026-12-25: since pull request 6 the repository has a
    release workflow (`.github/workflows/release.yml`: a draft of release notes per app, a published release and its tag when an app's
    version or `apps/<app>/release-channel` changes, a rolling `<app>-edge` pre-release), and `apps/linux/release-channel` says
    `stable`; but the only file it attaches is the extension's `.vsix`, so there is still nothing to download for Linux. What I would build, and what it needs from him:
    - *Which install can update itself.* A package manager (pacman, dnf) and Flatpak update the app themselves; an updater inside the app
      must not replace files it does not own, so for those it can at most say that a newer version exists. Only the user install of
      `install-user.sh` (a binary in `~/.local/bin`) or a downloaded tarball could replace itself. The app cannot always tell which it is:
      a file under `/usr` is a package's, one under the user's own folders is not, and `FLATPAK_ID` says Flatpak.
    - *Check only (no downloads).* "Check for updates" in the main menu and Settings, General, Updates with three choices: Never check,
      Check and tell me, Download and install. A check is one request to GitHub's releases API (ETag, at most once a day, never faster)
      that carries the user's IP and the running version, so it is disclosed in the setting and off until chosen. This part needs no new
      crate and could be built now, but there is nothing to find: no release exists, and the repository is private, so the request would
      need a token (or the repository public).
    - *Install.* Download over HTTPS, verify a signature against a public key embedded in the app (needs a crate such as `minisign-verify`,
      his OK first, and a signing key that only he holds and that never goes in the repository), refuse a version that is not newer,
      write beside the old file and rename over it. The app then does what step 4.6 built: it sees its file replaced and starts again.
      Without a signature check an "install automatically" would run whatever the network returns, so it is not built unsigned.
    - *To decide:* where releases come from (GitHub Releases of this repository, public or with a token), whether the app may ever replace
      its own binary (I would say only for the user install and only signed), who makes and keeps the signing key, and whether a
      package for Arch and a Flatpak come first (L6), since those bring their own updates.
    - *Built 2026-12-29, as agreed with him: check and download, no install.* Packages for Arch and Fedora are attached to the releases
      since pull request 6, so there is something to find. Settings, General, Updates: "Check for updates" (Never, Tell me, Download
      them), "Include builds from main" and a row to check now; "Check for Updates…" in the main menu; a banner in each window. The
      file is fetched with no token, its size and SHA-256 are checked against what GitHub lists for the asset, and the app shows the
      command to install it (`sudo pacman -U`, `sudo dnf install`, or `rpm-ostree install` on an image based system). Installing
      automatically stays unbuilt: it needs the password and a signature the app can check, and there is no signing key.
    - *Signing, still to do (written from general knowledge on 2026-12-29, not run or checked here).* The checksum GitHub lists is all that
      is checked today, and nothing is signed. For Linux: a signing key that only the author holds, never in the repository; the Arch
      package signed with `makepkg --sign` (a detached `.sig`) and the RPM with `rpmsign --addsign`, the public key and its fingerprint
      published in the README so that `pacman` and `rpm` can verify them; for the app itself to refuse an unsigned file it would also
      embed a public key and check a signature made with it (minisign or OpenPGP, a crate to add with the author's OK first). For macOS:
      a Developer ID Application certificate from the paid Apple Developer Program, the hardened runtime, notarization with `notarytool`
      and a stapled ticket; the current build is signed only with a personal development certificate for one Mac, and an updater in
      the app (such as Sparkle) has its own EdDSA key. For VS Code nothing needs signing for an updater: the extension is published
      to the Marketplace and to Open VSX with a publisher token, and VS Code updates it by itself.
    - *Build attestation, 2027-01-02.* The review of the Omarchy plugin in the marketplace found that a
      checksum from the release page binds nothing, since whoever edits the release edits both. The `linux-arm` job of the Release
      workflow now attests the four Linux packages (`actions/attest`, build provenance), so a reader can check with `gh attestation
      verify` that a package came out of the release run for a commit. No key of ours is involved: the signing key above is still open,
      and it is the route for pacman and rpm to verify a package by themselves. The step ran on GitHub on the `linux-edge` build of that day and the run
      succeeded; `gh attestation verify` was run on one package, and it needs `gh` signed in unless the bundle is fetched from the public API (the
      packaging notes give what was run).
24. **Hide merged branches in the sidebar.** Asked for by him, 2026-12-24: a quick way to hide the "merged" branches in the left panel.
    What is true in the code: both apps label a branch "merged" (macOS `sidebar-refs.swift` line 112, Linux `sidebar/rows.rs`), and the
    Linux core sets the flag in `read_refs.rs` with `git for-each-ref --merged=HEAD refs/heads`: local branches only, never the one
    checked out, and "merged" means merged into what is checked out, so a different checkout changes what is hidden. macOS has the label
    and no way to hide. **Built 2026-12-24**: a switch at the end of the Branches
    heading, kept in the settings, with "1 of 4" in the heading while some are hidden. **Changed 2026-12-29** (his go-ahead): "merged" now means merged into the main branch, not into the one checked
    out. The main branch is the one Branch Health already finds (`detect_base`: the remote's default branch such as `origin/main`, else
    `main`, `master`, `develop` or `trunk`), so the two screens agree. This is a change to Linux only: macOS still flags against the
    checked out branch (its own session can port it), and FEATURES.md says so.
25. **Branches, remote branches and tags as a tree.** Asked for by him, 2026-12-24: collapse and expand at each segment of the
    names (`anørak`, `feature`, `bugfix`, `chore`). **Built 2026-12-24**. Names are cut at
    their slashes by a pure function (`sidebar/tree.rs`, five tests); a folder row shows an arrow, its name and how many names are
    below it; the rows are opened and closed in place (hidden, not rebuilt) so that the keyboard and the scroll position stay; the
    state is kept by section and path, so a list read again keeps the folders as they were. Git does not allow a name to be both a
    branch and a folder of branches, so a name is one or the other. A switch for a flat list (Settings, Git, "Flat branch list") was added on 2026-12-25. Not built: the branches of the
    remote under a remote's own name only (they follow the same tree below it), and folders for stashes (they are not names with slashes).
26. **Lost and found: commits no branch reaches.** Asked for 2026-12-25 after seeing it in Gittree ("consult the local leftovers to
    restore a git branch hard reset"). Built 2026-12-25. What Gittree says about its own
    (read 2026-12-25 through a page reader, not tried): Lost and Found (Alt+Shift+D) searches the reflog and its own hidden snapshots
    for commits no branch points to, previews the message and the files, and keeps the chosen one on a new branch; a reset made
    outside the tool has no snapshot of its own, and what Git never stored cannot be recovered. Here, `atlas-core/src/lost_found.rs`:
    `find` (commits some reflog reaches and no branch, tag, remote branch, stash entry or HEAD does:
    `git log --reflog --not --branches --tags --remotes <each stash> HEAD`), `find_deep` (`git fsck --unreachable --no-reflogs`, which
    also finds a deleted branch whose reflog went with it, and a dropped stash), `detail` (message and files) and `keep` (a new branch
    `recovered/<words of the subject>`, numbered when the name is taken, made with `git branch --no-track`, so the checkout and every
    other branch stay). In the window: the main menu entry "Lost and Found…", the action `win.lost-found`, Alt+Shift+D, and the cheat
    sheet. Not built: a snapshot taken before a reset or a rebase (Git Atlas relies on the reflog and on `fsck` only), cherry-pick from
    the list, showing an unreachable commit in the graph. Not handled, read and not run: a detached HEAD of another worktree is not
    among the things `find` counts as alive, so commits only that worktree holds would show as lost.
27. **A preview in the Notch pane.** Asked for 2026-12-25: a preview that updates as the options are ticked. Built 2026-12-25. `settings/panes/notch_sample.rs` decides (pure, tested): the samples of the kinds that
    are on, with the words the activities really have, and what the bar shows at each step (nothing with the widget off, the icon and
    the count at rest, the pill with the next activity beside it). `notch_preview.rs` draws it with GTK widgets, not with the plugin's
    QML, so the icons are the app's and the theme's, not the widget's own glyphs, and the font and colours are the window's, not the
    bar's. It also draws the tray icon (with the amber dot) and the system banner for the samples that have one, following the three
    places of the Notifications pane. The pane is a box with the preview on top and the page below, so the preview stays in view while
    the switches scroll.
28. **Several accounts at once: GitHub, Codeberg, Sourcehut, GitLab, Bitbucket.** Asked for 2026-12-25 ("an option to combine several
    account"). Assessed, not built; it extends item 17. True in the code today (read 2026-12-25): one account per process
    (`github/session.rs` is "the GitHub account of this process"); the settings hold one host and one client id (`[github] host`,
    `client_id`); the Secret Service schema has the attributes `service` and `host`, so one token per host, and two accounts on the
    same host cannot be kept apart without changing the schema and moving the stored token; `atlas-github` is about 6,500 lines and the
    GitHub code of the window about 1,300, and every list, the feed, the notices, the tray and the widget read the one session. No
    other host has a client, and what was read about their documentation is in item 17 and is incomplete (Bitbucket's pages came
    back empty; the query for the current user on Sourcehut was not shown). The stages, each of which can ship alone:
    - A. **The account list**, no new host. An account is an id, a host, a login and a label; its token is kept under host and login
      (a migration moves the one token that exists); Settings, Accounts lists them with Add, Sign out and a default; a repository uses
      the account whose host matches its remote. GitHub only, so it also gives two GitHub accounts, or one on GitHub and one on an
      Enterprise host.
    - B. **The lists combine.** Pull requests and Inbox show the rows of every account with its name on each row; the counts of the
      feed, the notices, the tray and the widget add up and say which account; one that fails shows its own note and does not blank
      the others.
    - C. **One interface for a host**, in one crate that the window and the feed both call: who is signed in, what needs attention,
      the notifications, the detail and conversation of a pull request, and the writes, with a name for a pull request (GitLab: merge
      request) and for its checks (GitLab: pipeline). The GitHub code moves behind it unchanged.
    - D. **Forgejo, Gitea and Codeberg**: REST under `/api/v1` with a token header; the closest to GitHub in shape (pull requests,
      reviews, comments, notifications, commit statuses). The lists first, then the conversation, then the writes.
    - E. **GitLab**: merge requests, the to-do list for what needs the user, pipelines for the checks; a self-hosted host is like a
      GitHub Enterprise one.
    - F. **Bitbucket Cloud**: pull requests and statuses. Its documentation has to be read again first, and no notification feed is
      known, so its Inbox may stay empty.
    - G. **Sourcehut**: no pull requests (patches go by mailing list), so the pull request window does not fit it. At most a sign-in
      and a list of patches or builds, to be decided; not planned.
    Every host needs tests against a stand-in server, as GitHub has (`tools/mock-github-writes.mts`), and a first sign-in with a real
    account, which cannot be made here. Stages A and B carry the risk, because every window reads the session; each of D, E and F is
    a crate about the size of the read half of the GitHub client (an estimate: a few thousand lines). His decision of 2026-12-25: this is the last item
    of the plan, after everything else. Order proposed when it starts: A, B, C, D (Codeberg), E, F; G last or never. If only Codeberg matters, C and D can start with one account per host, which the keyring
    allows today, and A and B come after.

29. **Report a bug from the app.** Asked for 2026-12-29 ("a button to report bugs and a bug tracker/reporter in the system that would
    automatically create an issue in the repository"). Built as a dialog. What was not built, on
    purpose: a report sent without a person pressing the button. A crash report would go to a public issue tracker, and a backtrace or a
    log can carry paths, names and repository titles; it needs a consent screen and a way to read the text first, which is this dialog,
    so the next step toward it would be to offer this dialog after a crash, never to send from the crash itself. Not planned until asked.
30. **The spectrum of the inbox.** Asked for 2026-12-29 ("the settings should allow to decide the spectrum of the inbox gathered and
    shown within git-atlas"). Built 2026-12-29: A, B and C, with D left alone as agreed. Before it the code did this (read 2026-12-29): one request, `GET /notifications?all=true&is_done=false&per_page=50`,
    followed for at most 6 pages (300 threads), read and unread, kept out only when marked done, polled with an ETag so a quiet poll costs
    no rate limit (`atlas-github/src/fetch_notifications.rs`). The Reason and Repository filters and the search of the inbox page only
    narrow what is already fetched; the count of what needs attention (notch, tray, feed) is made from the same threads and from the pull
    request sections. The choices, each of which can ship alone, and what each changes:
    - A. **What is asked of GitHub.** Three modes: everything not done (today), only unread, only where you take part (the request's
      `participating` parameter: mentions, replies, review requests, assignments). Changes the traffic and what exists in the app at all.
      A fourth control, how far back (`since`), would also cap the 300 threads of a busy account.
    - B. **What is kept.** A switch per reason GitHub gives a thread (review requested, mentioned, assigned, security alert and the
      rest), and a list of repositories or organisations to hide or to keep. Applied when the poll arrives, so a hidden thread is not
      in the table, the counts or the feed. Costs nothing extra on the wire, but the app then holds less than GitHub shows.
    - C. **What counts.** Whether the attention number follows what is shown, or has its own set (for example: list everything, count
      only review requests and mentions). The notch, the tray and the widget read that number.
    - D. **The ceiling**: the 6 pages, as a setting for an account with more than 300 live threads.
    Built as proposed: A (the three modes; Settings, Inbox, three radio rows), B (a switch per reason, and a list of repositories or
    organizations; a left-out thread is not in the list, the sidebar badge, the notch, the tray or the feed, and a "Show hidden (N)" toggle at
    the foot of the inbox shows them again), C (the count follows the list, and one switch counts only review requests, mentions, team
    mentions and assignments). The rules are in `atlas-github/src/inbox_scope.rs` (no toolkit, unit tested), the four settings are the
    `[inbox]` group of `settings.ini` (written only when they are not the default), and the refresh interval stays in the Accounts pane. A
    change of mode drops the ETag and asks again; the other three only change what is shown and counted of what is held.

**Asked for by him, 2026-12-23: a lock on the focus on a commit in the graph.** "It is really tricky to keep the focus when using the
mouse." His rule, for every list that has details beside it: a press locks a row, and so does Return on the highlighted one; the pointer
and the arrow keys only move a highlight; the locked row keeps a border while the highlight is elsewhere, and the details follow the
lock only. Built for the graph, the pull request lists, the inbox, the Changes list and the files of a commit and of a pull request. Not built: Compare, which does not exist yet and must follow the rule when it does. The macOS pin
(key P) and the focus on a branch are separate things and unchanged.

**Where the Linux app differs on purpose:** a window for each repository where macOS has one window; the lists and the inbox are rows of
each window's sidebar, with the inbox as one row and its three tabs on the page, where macOS has "Unread" and "All notifications" rows;
closing a window forgets its repository while another is open, where macOS forgets only by hand; fonts follow the system and the
colours the Omarchy theme.

