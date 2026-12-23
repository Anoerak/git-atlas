# Git Atlas for Linux: plan

Written 2026-12-22. The macOS app (`../macos`, its `PLAN.md`) is the reference for what the product does; this file is only what is
different on Linux.

## Decisions

1. **Rust with GTK4 and libadwaita** (his choice, 2026-12-22, over a Swift core with a GTK window and over a TypeScript web window). The git and
   GitHub logic is therefore written again in Rust, ported from GitAtlasKit with the same format strings and rules. The VS Code extensions'
   TypeScript core stays the arbiter: parity tests will compare the Rust output with the extensions' own code, as the macOS tests do with
   `tools/dump-*.mts`, not with the Swift Kit.
2. **Arch first, and it has to work perfectly on Omarchy 4**, started from its launcher; Fedora second (his words, 2026-12-22).
3. **App id `dev.gitatlas.GitAtlas`**, the same as the macOS bundle id. It is the Wayland `app_id`, the name of the `.desktop` file and of the icon.
4. **Two crates.** `atlas-core` has no UI and two dependencies, both with his OK (2026-12-22): libc, to signal a whole process group, and
   `notify` with its default features off, for inotify (decision 10). It builds and tests without GTK. `atlas-gtk` is the window.
5. **No notch.** The nearest surfaces, checked on his machine with `design/research/omarchy-check.sh`: a Quickshell plugin (QML,
   `omarchy plugin add`) for the counts and a panel, freedesktop notifications (the name is on the bus), a tray icon (a StatusNotifierHost
   runs in the shell). Out of scope: Live Activities, widgets, Liquid Glass.
6. **Tokens go to the Secret Service, never to a file.** One runs on his Omarchy machine (gnome-keyring, `org.freedesktop.secrets`); whether it is
   unlocked at login was not checked. On a machine with none, the fallback is his decision.
7. **File names are snake_case** for Rust modules (the language requires it), kebab-case elsewhere.
8. **Two architectures.** His Omarchy machine is aarch64 (Arch Linux ARM, Omarchy on a Mac with Apple silicon), the usual Arch is
   x86_64. Packages must build for both; the L0 container run was x86_64 only.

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
    reason. The refs read runs on a worker with "Reading" in the status line. One process, one window per repository.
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
  - Not scheduled yet, in no milestone below: the files and diff of a commit (commit details), Compare, hiding and pinning branches,
    opening a file in an editor. Settings are added as the plan reaches what they control. The macOS look (capsules, spacing, row
    styling) waits for his PNGs, and Liquid Glass has no GTK counterpart: the nearest is flat translucent shapes with the same sizes.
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
    fixed blue accent where an Omarchy theme gives one. Later: hover cards (they need the commit details), the eye icon to hide a
    branch (hiding is not built).
- **L3, GitHub.** Client, Secret Service token store, pull request lists and inbox with the same polling rules as macOS (ETag,
  `x-poll-interval`), device flow and the SSO action. One host signed in at a time, as on macOS.
- **L4, the Omarchy surface.** The Quickshell plugin and its feed, notifications. (Theme following moved to L1 step 2.)
- **L5, write actions** as on macOS: branches, merge, rebase, release notes, where did this go, continuing and aborting an operation;
  Copilot commit messages through the `copilot` command line tool. (Stage, unstage and commit were done in L2 step 4.)
- **L6, packaging.** A `PKGBUILD` for Arch (binary and source variants), an RPM and a Flatpak for Fedora, the same icon set as macOS in
  hicolor sizes, a metainfo file.

## Not decided or not verified

- What `design/research/LINUX.md` section 1b lists as still open: what the theme hook receives, whether a theme switch changes gsettings, the
  plugin interface (placement, talking to an outside process), whether the keyring is unlocked at login. The rest was read on his machine.
- Verified on his machine: the Omarchy launcher lists and starts an app installed in `~/.local/share/applications`.
- The window was seen on Hyprland on 2026-12-22. The error state, a repository with tags or ahead and behind, the dock
  icon and the launcher itself were not.
- Theme following is done on the palette and the mode (L1 step 2). Not done: the macOS look itself (tokens, sizes, the status capsule), which
  waits for the PNGs of the graph window, the pull request window and Settings. A theme switch changes gsettings in a detached retint that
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
  than the README says. Not checked on a machine with an older libadwaita.
- The commit box and the stage buttons were seen on headless sway only (cairo), through a throwaway hook that emitted `clicked` on the
  buttons and called the handlers of S, U and Ctrl+Enter. No real key press or pointer click reached them, so the key controllers
  themselves are untested (gtk4-rs 0.11 has no `test_widget_send_key`), and nothing was seen on Hyprland. `--pathspec-from-file` with
  `add` and `reset` works with git 2.56 here; the oldest git that has it for both was not checked (I believe 2.26).
- The refresh on Hyprland: not run. Ages in the window ("1 min") only move when a refresh changes something, they do not tick by themselves.
  A refresh reads as many commits as are loaded (100, plus 500 for every "Show more commits").
- Whether a second start brings an existing window forward on Hyprland: not run. `misc:focus_on_activate` is true there, and sway did not
  move focus without an activation token.

