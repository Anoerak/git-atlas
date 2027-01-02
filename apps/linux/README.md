# Git Atlas for Linux

The Linux app of Git Atlas, a Git client built around a commit graph, with pull requests and a notification inbox. It sits next to the
macOS app in `../macos` and the VS Code extension in `../vscode`. Arch first, and it has to work perfectly on Omarchy, started from the
launcher like any app; Fedora and Bazzite second. [PLAN.md](PLAN.md) has the decisions and the milestones,
[design/research/LINUX.md](design/research/LINUX.md) what Omarchy ships and what is still unverified, and [FEATURES.md](../../FEATURES.md)
what each app does.

**Status: version 1.2.2.** Run on Omarchy (Arch Linux ARM, aarch64) by its author. CI builds the Arch package and the Fedora 45 RPM for x86_64 and aarch64 after a merge; an RPM built locally
runs on a Bazzite 45 machine (x86_64); the
Plasma widget has run on Plasma 6 on Bazzite and the GNOME extension has only run against stand-ins. For each part, [PLAN.md](PLAN.md) lists what is not verified and what was only read or
compiled.

## Install

- **A package**, from the releases of the repository (`linux-edge` holds the newest `main`): on Arch `sudo pacman -U git-atlas-<version>-<arch>.pkg.tar.zst` (`x86_64` or `aarch64`; the releases up to 1.1.0 hold the x86_64 one only, and [packaging/README.md](packaging/README.md) has the recipe that builds one for aarch64),
  on Fedora `sudo dnf install ./git-atlas-<version>.fc45.<arch>.rpm`, on Bazzite `rpm-ostree install ./git-atlas-<version>.fc45.<arch>.rpm` and a reboot. The packages need git,
  GTK 4.14 or newer, libadwaita 1.8 or newer, libsoup 3 and libsecret; a keyring such as gnome-keyring or kwallet keeps the GitHub token.
  [packaging/README.md](packaging/README.md) has the details and what was run.
- **From the source, for one user**: `tools/install-user.sh` builds and installs into the home folder and needs no root.
- `git-atlas --version` prints the version and, for a package, its build number.

## What it does

Parts of this were read from the code and run against local repositories or a stand-in server only; PLAN.md lists what is not verified.

### The graph and the sidebar

- A window that shows the first 100 commits of one repository as a graph table ("Show more commits" adds 500): lanes and nodes, branch, tag and stash badges, author, hash and age, and the uncommitted row first, in the colours of the current Omarchy theme.
- A sidebar lists the branches, remotes, tags and stashes; pressing one shows its commit, and a branch can be kept in focus so that the rest of the graph fades.
- Branch, remote branch and tag names are a tree cut at their slashes (`anørak`, `feature`, `linux`, then the name): a folder opens and closes with a click, Return or Space, or with Right and Left on the keyboard, Left on a name goes up to its folder, and a folder that holds the branch checked out carries the accent so that a closed one still says where it is. The folders you closed stay closed when the list is read again.
- The eye at the end of the Branches heading leaves out the branches merged into the main branch (origin/main, else main, master, develop or trunk; kept in the settings, and the heading says "1 of 4" while some are hidden).
- The lanes and the focus are compared with the VS Code extension's own code.
- The window follows the repository: it reads it again about 0.3 s after a file, a commit or a branch changes.
- The eye on a branch row hides it from the graph, the Branches chip above the list picks the ones to draw, and the sliders next to it set what the list shows (remote branches, tags, stashes, first-parent only) and how it is folded (plain commits in runs of N or more, and Today, Yesterday, Last 7 days and month headings).
- A commit can be pinned with a note (P on the list, or its menu): the pins are kept in the app's own file, never in git, and listed in a Pinned section of the sidebar.
- Without an Omarchy theme the window takes the colours of the macOS app.
- Commit authors have their picture, from Gravatar or from GitHub for a noreply address, over their initials (see Settings below).
- The graph locks a commit (the head one at first) and a column on its right shows the message, the author with the date, the parents and the files of that commit as a folder tree or a list; a file opens its diff against the first parent in a panel under the graph.
- In the graph, the pull request lists, the inbox, the Changes list and the file lists a press on a row, or Return on the highlighted one, locks it: the locked row keeps a border and its details (or its diff) stay, while the pointer and the arrow keys only move a highlight.

### Changes and commits

- The Changes page lists the files that differ in four groups (conflicts, staged, changes, untracked) as a folder tree or a flat list, and a panel under it shows the diff of the file you open, inline or side by side, and stays on that file as the repository changes.
- Files are staged and unstaged (a button on a row, "Stage all" on a group, S and U on the list) and committed from a box under the list, with Amend and the message of a hook that refused; a merge, rebase, cherry-pick or revert that stopped shows a note in its place.
- Changes to a file can be thrown away from its menu (the Menu key), from the arrow on its row, or all of a group at once with "Discard all" on Changes: the question says what is lost. An untracked file, or one added with `git add -N`, is deleted, and a file renamed that way gets its old name back. Nothing is discarded when it would delete more than that: what now stands in the way of a file that comes back, a folder that took the place of a file to be deleted, or a file behind a link that replaced its folder.
- Folders in the Changes tree fold, and can be staged, unstaged and discarded as a whole.

### Branches, stashes and history

- A stash has its own menu on the sidebar (Apply, Pop, Drop), a branch can be renamed there, a remote branch deleted on its remote and a tag pushed.
- The main menu opens three dialogs for the repository shown: Undo and Reflog (where HEAD has been, with Undo for the newest move, Restore for a branch and Branch for any entry), Lost and Found (Alt+Shift+D: commits that no branch, tag, remote branch or stash reaches any more, such as after a hard reset or a deleted branch, with their message and files, and Keep as branch to give one a new branch without moving anything else; Search deeper reads every object to find what the reflogs forgot) and Branch Health (merged, gone, stale and unmerged branches, local and remote, oldest first, to delete together).
- The menu of a commit has "Rebase … onto This…", "Interactive Rebase … onto This…", "Move Branch Here" (a submenu of the local branches), "Cherry-pick onto Branch" and "Where Did This Go?…"; the menu of a branch has "Release Notes since Here…", and the main menu "Release Notes…". Each shows what it will do (the commits, whether it is a fast-forward, a trial merge) before anything moves.
- "Merge into …" tries the merge on a copy first. The dialog says what comes in (commits and files, lines added and removed), whether it would conflict and in which files, whether your uncommitted changes touch files the merge also changes, and whether staged changes would block a merge commit; it offers to fast-forward when possible or to always create a merge commit, and nothing changes until Merge is pressed.
- Interactive Rebase opens an editor for the commits of the checked-out branch that are not on the target, newest first. Each row has an action (pick, reword, edit, squash, fixup, drop; the letters P, R, E, S, F and D set it on the selected row), a handle to drag the row, and Alt with Up or Down to move it by keys. A row that melts into the one below shows it, a reworded or squashed row has a button for its message, and a commit already on the upstream branch is marked, since changing it needs a force push. While you edit, git replays the plan on a copy in the background, so a conflict is shown on its row and in the tags above the list before anything runs; no branch, file or setting changes until Start Rebase, which can stash the local changes first and keep the old branch under a backup name. A merge commit, or a commit whose change the target already has, is shown as not replayed and cannot be edited.
- A card rises when the pointer rests on a commit or on a branch of the side panel (the last commit, where it stands against its upstream and against the main branch, whether a merge would conflict, the commits of the last 14 days); a press, a scroll or leaving the row closes it, and Settings, Git has a switch and the delay.

### Fetch, Pull and Push

- The header carries one status line (repository, branch and how far it is from its remote, what git is in the middle of, the changes, the age of the last fetch).
- Next to the sidebar button the header has Fetch, Pull and Push for the repository shown, each with its word beside the icon until the window is narrower than 820 px (Ctrl+Shift+F, Ctrl+Shift+L and Ctrl+Shift+P): Pull carries the commits behind and Push the commits ahead.
- A pull of two histories asks whether to merge or rebase, a branch with no upstream is published to the only remote or to the one you pick, and a branch rewritten here needs a force push, which asks first and is off until "Allow force push (with lease)" is on in Settings; git's own output is shown when a run stops.

### Compare and Search

- Two pages are read only. Compare (Ctrl+5) puts two refs side by side, from a branch, a tag or a commit: the commits only on each side, the files that differ (a tree or a list, with the diff of a file in the panel under it), three ways to read it (tips, since the branches split, or the base against the working tree) and, for tips, whether merging the second into the first would conflict, checked with `git merge-tree` without touching the repository or the working tree.
- The menu of a branch offers "Compare with" the checked out one, and the menu of a commit offers "Select for Compare" and then "Compare with" on another commit.
- Search (Ctrl+6, or Ctrl+F on a repository page) looks in the whole history, not only the commits the graph has loaded (the branches, remotes and tags of the graph's filter), for a message, an author, a hash, a changed line or a file name, with a case switch, a regular expression switch, an author, a path and a date range; a result shows its matching line, and Return on it shows the commit in the graph. A regular expression in Content finds the right commits and names the file but does not mark the line, because git does not say which line matched.

### The GitHub account

- A GitHub token can be saved: the main menu has "GitHub account", where a token and a host are checked with GitHub and kept in the Secret Service of the session (never in a file), picked up again at the next start, and removed by Sign out.
- With the client ID of an OAuth app that has the device flow on (a row in Settings), the dialog also offers to sign in with the browser: it shows a code to type on the host, and the token comes back as an ordinary OAuth token.
- When GitHub says a token needs authorising for single sign-on, the pull requests page and the main menu offer "Authorize token for SSO".

### Pull requests and the inbox

- Once signed in, the pull requests are read in the background (every five minutes by default, one to thirty in Settings).
- As in the macOS app they are not a window of their own: the sidebar of every repository window, and of the window that asks for a repository, starts with the four lists (needs you, mine, drafts, all open, Ctrl+1 for the first) and the inbox (Ctrl+2), each with its count, above the pages and the refs of the repository (Graph is Ctrl+3, Changes Ctrl+4).
- A list shows the pull requests grouped by section, a state icon, the checks and the age on each row, a filter bar and a search, and the header's status line starts with the counts.
- The inbox (Ctrl+2): the notifications read every minute by default, in three tabs (unread, all by day, participating) with filters and a search; a thread is opened, finished (D) or muted (M), and the unread count shows beside the lists.
- A button under the list, "GitHub inbox", opens the inbox on the web, for the messages that GitHub's API does not carry.
- Settings, Inbox decides what the inbox gathers, shows and counts: what is asked of GitHub (everything not done, only unread, or only where you take part, which is GitHub's own filter), a switch for each reason a thread can have, repositories and organizations to leave out (`owner/name` for one repository, `owner` for all of an organization's), and a switch that counts only the unread threads where you were asked to review, mentioned or assigned. A thread left out is not in the list, the badge of the sidebar, the notch, the tray or the widget; it stays one click away under "Show hidden (N)" at the foot of the inbox. Changing what is asked makes the app ask again at once; the rest only changes what is shown of what it holds.
- A column at the right of both tables shows the locked pull request: the table's line at once, then what GitHub says (the reviewers still waited for, each check with its time, the files as a tree or a list), with Open on GitHub, Show in Graph and Copy Link.
- The conversation changes the pull request too: a comment box (Ctrl+Return sends), Edit for the title and description, Labels, Assignees, Milestone, Projects, Reviewers, Review (comment, approve or ask for changes), Merge with the methods the repository allows (or auto-merge, or merging past a blocked branch where the account may), Close and Reopen, Convert to draft and Ready for review, and Reply and Resolve on a thread.
- A comment carries its reactions (a click gives or takes back your own) and, where the account may, Edit and Delete.
- A button that GitHub would refuse for the account is not drawn, and when GitHub refuses a change its own sentence shows with the status.
- "Open a Pull Request…" in the main menu, a form with the base branch, a title and a description from the repository's template, "Create as a draft", labels, assignees and a milestone.

### Writing with an assistant

- The Write button of the commit box (Ctrl+Shift+M) and of the new pull request form asks an assistant for a message, a title, a description, labels and a milestone: the command line tool of Claude, OpenAI, Gemini or GitHub Copilot, each with its own sign-in, or a command you type ("Other"). It shows what would be sent, and to whom, before it sends it, leaves out lock files, minified files and files that may hold secrets, and runs the tool in an empty temporary folder.
- How far each tool is kept to text is said in Settings, Git, Assistant: Claude, Copilot and the sandbox of Codex are; Gemini CLI has no switch for it. Copilot and Gemini may keep their own history of a run on this computer.

### Keys, menus and panels

- Every shortcut is in one list, the cheat sheet: Ctrl+? , Keyboard Shortcuts in the main menu, or the Shortcuts pane of Settings.
- The Welcome Guide in the main menu, six short steps that also open on the first start, says where it is.
- The panels have keys: Ctrl+B or F9 for the sidebar, Ctrl+I for the details beside the list (commit, pull request or thread), Ctrl+J for the diff or conversation under it, and Ctrl+M for the commit message box, from any page.
- The menu key (Menu or Shift+F10), or a right click, opens the menu of a commit, a branch, a remote branch, a tag or a file in the graph, the sidebar and the Changes list.
- A key shows the panel and puts the keyboard in it; pressed again with the keyboard inside, it hides the panel and goes back to the list.
- "Report a Bug…" in the main menu opens the report as text you can edit: it starts with the version and build, the distribution, the desktop and the GTK and libadwaita versions, and holds nothing of your repositories, paths or token. "Open on GitHub" opens the new issue page with the title and text filled in (a report too long for an address is copied and the empty page opens). "Create Issue" makes the issue in the Git Atlas repository with the account signed in on github.com, labelled `bug`; it asks nothing more, because the dialog is the confirmation, and it needs a token that may write issues. It refuses a report you have not written anything in.

### Repositories

- "Scan a Folder for Repositories…" (Ctrl+Shift+O) adds every repository up to three levels down, and the Delete key on a repository row takes it out of the list after asking.

### Outside the window

- The launcher entry takes the `gitatlas://` scheme, so a widget or a script can open a page (`gitatlas://pulls`, `inbox`), a pull request (`pull?url=`), a repository that is open (`changes?path=`, `graph?path=`, `editor?path=`, the path percent-encoded) or fetch every open repository (`fetch-all`), in the window that runs or in one it starts.
- The app writes a small feed of what needs you and of the state of its open repositories to `feed.json` in its state folder (`~/.local/state/git-atlas/`), for the shell to read; it holds no token.
- The widget in `shell/` reads it (a plugin of the Omarchy shell, a Plasma widget, a GNOME Shell extension): in the bar the count of what needs you, and while something runs a pill with the live activity (a stopped rebase or merge, a push, checks, a merge, a review asked); a click opens a card with the graph, the changes with a commit box, the pull requests and the inbox, and every change it makes goes through the app. A launcher entry and an icon.

## Layout

- `crates/atlas-core`: git logic, no UI, two dependencies (libc, to stop a whole process group, and notify, for inotify). The git runner (timeout, cancel, output cap),
  the readers (refs, log, status, graph rows with their lanes), ported from GitAtlasKit, and the repository watcher. Builds and tests without GTK, on any Unix system with git.
- `crates/atlas-github`: the GitHub client, no UI and no network code of its own (a transport trait; two dependencies besides `atlas-core`, serde_json and html5ever). Hosts and
  endpoints, GraphQL and REST with the retries, waits, ETag and paging of the macOS app, the token check, the pull request search and its
  mapping, the token store trait, signing in (with a token or the device flow), restoring a sign-in and signing out, the pull request sections, state, filters,
  repository labels and remote addresses, the notifications (mapping, views, day groups, polling with the ETag, read, done and mute),
  the detail of one pull request (reviewers, checks, files), its conversation (comments, reviews, threads, the merge box), with GitHub's
  cleaned HTML read into blocks, and the patch of each file; the update check (the releases, the package that fits this system, its checksum).
- `crates/atlas-gtk`: the `git-atlas` binary, GTK4 and libadwaita (libadwaita follows the system light or dark setting).
- `data/`: the `.desktop` launcher entry, the D-Bus service file that lets a call from the shell start the app, and the icon, all named by
  the app id `dev.gitatlas.GitAtlas`.
- `shell/`: the widget of each shell, all reading the same feed: the Omarchy plugin (`anoerak.git-atlas`, QML and one script of logic, which
  the other two reuse), `plasma/` (a Plasma 6 widget) and `gnome/` (a GNOME Shell extension), `build.sh` that makes the Plasma and GNOME
  packages from them, `check.sh` for the checks and an `install.sh` for each. See "The shell widgets" below.
- `crates/atlas-gtk/src/tray/`: the tray icon, which works on any desktop with a StatusNotifier host. See "The tray icon" below.
- `tools/private-keyring.sh`: runs a command on a private session bus with a keyring of its own, for the tests of the token store. The bus
  starts the secrets service and nothing else from `/usr/share/dbus-1/services`: the desktop portal and its file chooser are out of reach
  of a test, so a test cannot start the desktop's own programs.
- `tools/mock-github-writes.mts`: the macOS stand-in server with the pull request writes added (comments, edits, labels, reviewers, reviews, merge,
  close, draft, auto-merge, threads), kept in memory and listed at `/__mock/writes`; `MOCK_PERMISSION`, `MOCK_ADMIN`, `MOCK_FAIL` and `MOCK_TRACE`
  change what it allows (needs node).
- `tools/dump-pull-detail.mts`: prints how the extension's mapper reads the stand-in server's pull request details and some odd nodes, for the
  parity test (read only, needs node).
- `tools/dump-pull-conversation.mts`: the same for the conversations (read only, needs node).
- `tools/dump-notification-text.mts`: prints the words and filters of the extension notification code, for the parity tests (read only, needs node).
- `tools/install-user.sh`: builds and installs for the current user (`~/.local/bin`, `~/.local/share/applications`, no root), with the translations
  in `~/.local/share/locale`.
- `po/` and `tools/i18n.sh`: the texts of the window and their translations. See "Translations" below.
- `shell/po/`, `shell/anoerak.git-atlas/i18n/` and `tools/shell_i18n.py`: the same for the three widgets.
- `packaging/` and `tools/install-files.sh`: the recipes for an Arch package (one that CI builds, one for the AUR) and an RPM (Fedora, Bazzite), and `packaging/build-number.sh`, which gives the build
  number of an edge package. See "Packaging" below.
- `rustfmt.toml`: the code style (width 120). The commit that reformatted everything is in `.git-blame-ignore-revs` at the root of the
  repository, so `git blame` skips it (GitHub does that by itself; locally: `git config blame.ignoreRevsFile .git-blame-ignore-revs`).
- `design/research/`: research notes and `omarchy-check.sh`, a read only script to run on the Omarchy machine.

## Build and run

Needs Rust, git, and the GTK4 (4.14 or newer, for the path drawing) and libadwaita (1.8 or newer: the keyboard shortcuts dialog is new in 1.8, and 1.6 defines the CSS colour variables the theme following uses) development packages, libsoup 3 (Gravatar and GitHub), libsecret (the token store) and `glib-compile-resources`, which bundles the app's own icons into the binary (Arch: `pacman -S rust gtk4 libadwaita libsoup3 libsecret`, the tool comes with glib2; Fedora: `dnf install rust cargo gtk4-devel libadwaita-devel libsoup3-devel libsecret-devel glib2-devel`; Ubuntu 26.04, as the CI job does: `apt install libgtk-4-dev libadwaita-1-dev libsoup-3.0-dev libsecret-1-dev`). At run time https needs glib-networking (it is installed with GTK on Arch and Fedora desktops); without it the pictures stay initials. A token needs a Secret Service on the session bus (gnome-keyring on Omarchy); without one the sign-in says so and nothing is kept.

```bash
cargo test -p atlas-core          # the git logic; a Mac skips the watcher and other Linux-only tests
cargo run -p atlas-gtk -- /path/to/repo
cargo fmt --all --check           # the style of rustfmt.toml; the CI job runs it too
tools/install-user.sh             # installs with a launcher entry
tools/private-keyring.sh cargo test -p atlas-gtk github::secret -- --include-ignored   # the keyring tests, on a private keyring
```

The window follows the current Omarchy theme (palette and light or dark) and changes live when the theme is switched; without
Omarchy's state folder it takes the colours of the macOS app on libadwaita's backgrounds. One process, and a window holds several repositories: the sidebar lists them under "Repositories" with their number of changes, and each
one keeps its own graph, changes, commit message, selection and reader while another is shown. `git-atlas /path` opens that repository in
the window you are in, or shows it when a window has it already (a folder inside a repository counts as that repository). Ctrl+O asks
for a folder, Ctrl+N opens another window, Ctrl+Page Down and Ctrl+Page Up go to the next and the previous repository of the window, and
a right click, the Menu key or Shift+F10 on a row of the list offers "Remove from Git Atlas", which leaves the folder alone. Started
again without an argument it brings a window forward; started first without one, it opens the windows that were open before with their
repositories and the current folder when that is a repository root, and with none of them it asks for a folder. They are kept in
`$XDG_STATE_HOME/git-atlas/session` (usually `~/.local/state/git-atlas/session`): one block of paths per window, a blank line between
them, a star on the repository that was shown. Closing a window takes it out of the file while another window is open, the last one
closed stays, and Quit (Ctrl+Q, or in the main menu) keeps all of them. A folder that is no longer a repository is dropped at the next
start. A file written before windows held several repositories reads as one window.

The app ends with its last window, unless Settings, General has "Keep running when the last window closes" on. `git-atlas --background`
starts without a window and restores nothing; it stays up until Quit, or until a window has been opened and closed (then that setting
decides), and a second `--background` while it runs does nothing. Quit ends the app even when it is kept running, and so do SIGTERM,
SIGINT and SIGHUP: the feed then says `running: false` and the open repositories are kept. With no window, `gapplication action
dev.gitatlas.GitAtlas quit` ends it, and `git-atlas` again brings a window back.

Notices: with Settings, Notifications, System notifications on (it is at first), the app hands a banner to GLib, which gives it to the
desktop's notification service (the Omarchy shell's own daemon takes it, with its buttons). Four things send one: a merge, rebase,
cherry-pick or revert that stops with files in conflict, a review asked of you, the checks of a pull request of yours turning failing,
and a pull request of yours that was merged. None is sent while a Git Atlas window has the focus, and the first read after a start or a
sign-in only remembers what is there. A click on a banner shows the Changes page of the repository, or the pull request locked in the
list that holds it (its page on GitHub when no list does, as for a merged one); the buttons open the editor (`code <folder>`, which
needs VS Code's command in the PATH), the graph, GitHub or the checks. They work with no window open when the app is kept running. A
push that finishes is not announced, and the macOS app does not announce it either.

## Translations

The window follows the system language: `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` or `LANG`, and only for a language whose locale is generated on the
machine, as for any GTK program, unless Settings, General, Display language picks one of the fifteen (a restart applies it). Dates and ages follow it too (the names of the days and months come from the system's `LC_TIME`).
Fifteen languages ship in `po/`: French, German, Spanish, Italian, Dutch, Portuguese (Brazil), Russian, Japanese, Korean, Simplified
Chinese, Danish, Swedish, Norwegian Bokmål, Finnish and Icelandic. They are machine translations, the header of each file says so, and
they need a read by a native speaker. A text with no translation, and a language with no catalog (plain Portuguese, for one: only the
Brazilian catalog ships), shows in English.

```bash
tools/i18n.sh update          # find the texts in the sources and merge them into every po/<language>.po
tools/i18n.sh check           # the template is current and every catalog compiles with its placeholders intact
tools/i18n.sh build DIR       # compile into DIR/<language>/LC_MESSAGES/git-atlas.mo
tools/i18n.sh new sv          # start a language
```

It needs the gettext tools (`xgettext`, `msgmerge`, `msgattrib`, `msgfmt`, `msginit`). `tools/install-user.sh` compiles the catalogs into
`~/.local/share/locale` (it warns and leaves the app in English when `msgfmt` is missing); the program looks in `share/locale` beside the folder
of its binary, then in `$XDG_DATA_HOME/locale`, and a debug build reads `GIT_ATLAS_LOCALE_DIR` first. In the code a text is shown through
`tr("…")`, a text with a number through `tr_nf!("{count} file", "{count} files", n)` and a sentence with a value through `tr_f!("… {name}", name = x)`
(`crates/atlas-gtk/src/i18n.rs`), and a text in a table that is shown later is marked with `n_("…")` and translated where it is shown.
Never glue a sentence from pieces: another language orders the words differently.

What is translated: the window and its dialogs: the sidebar, the header, the graph, the details of a commit, the pull request and inbox
pages and the conversation window with its forms, the Changes and Compare pages, the commit box, the menus, the toasts, every pane of
Settings, the shortcuts sheet, the Welcome guide, the notices and the tray menu, and the three widgets (below). Still English: the
sentences that git writes itself (they come in the user's language when git has it), the prompts handed to the assistant, the release
notes, the long stories of "Where did this go" and of the plans to move or pick commits, the titles of the pull request section groups,
the text of the launcher entry that autostart writes, some sentences about a reflog entry or a ref action, and the sample data of the
Notch preview. A text that is added later is English until the catalogs are updated.

The three widgets have a catalog of their own, in the same fifteen languages, because they run in other programs and read other formats.
The sentences are written whole in English in `Model.js` (the logic the three share) and in the QML files, with `{name}` places for what
changes, and `tools/shell_i18n.py` collects them into `shell/po/<language>.po`. From those `shell/build.sh` makes the `.mo` catalogs that
Plasma (`contents/locale`, domain `plasma_applet_dev.gitatlas.widget`) and GNOME Shell (`locale`, domain `git-atlas@gitatlas.dev`) read,
and `tools/shell_i18n.py json` writes the flat JSON catalogs of the Omarchy kit (`shell/anoerak.git-atlas/i18n/<code>.json`), which follow
the language of the shell live, with no restart.

```bash
python3 -I tools/shell_i18n.py update     # collect the texts of the widgets and merge them into every shell/po/<language>.po
python3 -I tools/shell_i18n.py missing fr # the numbered texts that a language still lacks
python3 -I tools/shell_i18n.py json       # write the JSON catalogs of the Omarchy plugin from the po files
python3 -I tools/shell_i18n.py check      # current, complete, the same places as the English, no dash, JSON up to date
```

## Settings

The menu button in the header opens Settings (Ctrl+comma). They are kept in `$XDG_CONFIG_HOME/git-atlas/settings.ini` (usually
`~/.config/git-atlas/settings.ini`), apply to every window at once, and a window that is open follows a change without a restart.

The window is laid out as the macOS app's: a sidebar of panes on the left, the chosen pane on the right. The arrows in the sidebar switch
the pane at once, Tab goes from the sidebar into the pane and back, and Escape closes the window. Under about 500 px wide the sidebar and the
pane take turns (Return or a click opens a pane, Escape goes back to the list). A pane is there when it has rows, so the macOS pane
Repositories is not drawn empty; it comes with the work that fills it.

| Pane          | Setting                                                     | Does                                                                                                                                                                                                                                                                                                                                                                                                                                                      | Default                   |
| ------------- | ----------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------- |
| General       | Display language                                            | The language of the window and its dialogs, and of the tray menu and the notices by the same lookup: the system's own, English or one of the fifteen. It is read at the start, so a change shows a Restart button. The widgets on the bar follow the desktop's language                                                                                                                                                                                                                     |
| General       | Updates                                                     | Check for updates: never, tell me, or download them (once a day, off until chosen, with your GitHub account); builds from main; and a row to check now. The window shows what it found and, when the package is fetched, the command to install it. Git Atlas does not install it: that needs your password.                                                                                                                                                                                |
| General       | Author pictures                                             | See below                                                                                                                                                                                                                                                                                                                                                                                                                                                 | on                        |
| General       | Keep running when the last window closes                    | The pull requests, notifications and feed stay current with no window; see above                                                                                                                                                                                                                                                                                                                                                                          | off                       |
| General       | Open at login                                               | Writes `~/.config/autostart/dev.gitatlas.GitAtlas.desktop` with `--background`, or removes it. The switch shows whether that file is there and enabled, so it follows a file changed by hand                                                                                                                                                                                                                                                              | off                       |
| General       | Welcome guide                                               | A switch that shows the tour at the next start, and a button that shows it now                                                                                                                                                                                                                                                                                                                                                                            | off                       |
| Appearance    | Look                                                        | Automatic (the Omarchy theme, else the macOS app's colours), GNOME, Fedora, Bazzite, Windows, Catppuccin Mocha and Latte, Nord, Dracula, Gruvbox, and any look of your own in `~/.config/git-atlas/looks/<name>/` (a `look.css`, and optionally `look-dark.css`, `look-light.css`, a `colors.toml` in the format of an Omarchy theme and a `look.ini` with `name` and `about`). Changes at once; a look of your own is read again when its folder changes | Automatic                 |
| Appearance    | App icon                                                    | Default, Omarchy (drawn in the colours of the theme), GNOME, Fedora, Bazzite, Windows or Mono (the last three in the colours of those systems, not their logos), for the launcher, the window and the tray. A copy is written to `~/.local/share/icons/hicolor/scalable/apps`; the Default removes nothing but puts the original back over an earlier choice                                                                                              | Default                   |
| Notifications | Bar widget                                                  | Whether the widget of the shell shows at all; off hides it (the feed says so, the widget goes)                                                                                                                                                                                                                                                                                                                                                            | on                        |
| Notifications | Tray icon                                                   | Whether the tray icon is there                                                                                                                                                                                                                                                                                                                                                                                                                            | on                        |
| Notch         | Preview                                                     | The bar as the widget draws it, going through sample activities of the kinds that are on, with the tray icon and the system banner when those places are on. It stays at the top while the switches scroll, and follows them at once                                                                                                                                                                                                                      | always                    |
| Notch         | Show live activities                                        | Whether the feed carries the live activities, which the shell widget shows in the bar                                                                                                                                                                                                                                                                                                                                                                     | on                        |
| Notch         | the five kinds                                              | A stopped rebase, merge or cherry-pick; a push in progress; checks running on my pull requests; a merged pull request and a review requested (those two show for 6 seconds). Greyed out while the master switch is off, and they keep their choice                                                                                                                                                                                                        | all on                    |
| Notifications | System notifications                                        | The banners of the notices above                                                                                                                                                                                                                                                                                                                                                                                                                          | on                        |
| Notifications | Quiet for 1 hour                                            | No banner and no toast for an hour; the activities that are running stay in the widget. It is kept as the moment it ends, so a restart does not end it                                                                                                                                                                                                                                                                                                    | off                       |
| Inbox         | Ask for                                                     | Everything not done (the default), only unread, or only where you take part. A change asks GitHub again at once                                                                                                                                                                                                                                                                                                                                           |
| Inbox         | Show threads about                                          | A switch for each reason a thread can have; off leaves those threads out of the list and the count, and they stay under "Show hidden"                                                                                                                                                                                                                                                                                                                     |
| Inbox         | Leave out repositories and organizations                    | A list; `owner/name` hides one repository, `owner` all the repositories of an organization. Typed in lower case, one row each to remove                                                                                                                                                                                                                                                                                                                   |
| Inbox         | Count only what needs you                                   | The number in the notch, the tray and the window counts the unread threads where you were asked to review, mentioned or assigned, and no others                                                                                                                                                                                                                                                                                                           |
| Git           | Diff layout                                                 | What a diff opens in; the buttons in a diff's header change that one panel only                                                                                                                                                                                                                                                                                                                                                                           | inline                    |
| Git           | Added lines, Removed lines                                  | The colour of those lines, their number column and their sign, one pick for a light window and one for a dark one, with a sample of each and "Reset the colours"                                                                                                                                                                                                                                                                                          | the theme's green and red |
| Git           | Remote branches, Tags, Stashes                              | Whether the graph reads and shows them                                                                                                                                                                                                                                                                                                                                                                                                                    | on                        |
| Git           | First-parent only                                           | Hides commits that were merged in from other branches                                                                                                                                                                                                                                                                                                                                                                                                     | off                       |
| Git           | Commits per page                                            | The first read, and each press of "Show more commits" (50 to 5000)                                                                                                                                                                                                                                                                                                                                                                                        | 500                       |
| Git           | Allow force push (with lease)                               | After a rebase or a reset, publishing the branch needs a force push. It refuses if somebody else pushed since your last fetch.                                                                                                                                                                                                                                                                                                                            | off                       |
| Git           | Changed files                                               | List or tree on the Changes page (its own button changes it too)                                                                                                                                                                                                                                                                                                                                                                                          | tree                      |
| Git           | Flat branch list                                            | One list with the whole name of each branch, remote branch and tag, instead of folders at each slash                                                                                                                                                                                                                                                                                                                                                      | off                       |
| Git           | Show details when the pointer rests on a commit or a branch | The cards of a commit and of a branch                                                                                                                                                                                                                                                                                                                                                                                                                     | on                        |
| Git           | Card delay                                                  | How long the pointer rests before a card rises (100 to 2000 ms)                                                                                                                                                                                                                                                                                                                                                                                           | 500 ms                    |
| Git           | Show the Write buttons                                      | The assistant's button in the commit box and in the new pull request form                                                                                                                                                                                                                                                                                                                                                                                 | on                        |
| Git           | Ask before sending                                          | A dialog that says what is sent, and to whom, each time; "Send, and do not ask again" turns it off                                                                                                                                                                                                                                                                                                                                                        | on                        |
| Git           | Provider, Model, Path, Command                              | Claude, OpenAI, Gemini or GitHub Copilot (their command line tools, with their own sign-in) or Other, your own command, which gets the prompt on its standard input; the model and the tool path are kept for each tool                                                                                                                                                                                                                                   | GitHub Copilot            |
| Accounts      | GitHub account                                              | The account page of the sign-in dialog (who, host, when the token ends, the single sign-on link, Sign out); signed out, "Sign in..." opens the dialog                                                                                                                                                                                                                                                                                                     | signed out                |
| Accounts      | Refresh pull requests, Refresh notifications                | How often GitHub is asked again (1 to 30 minutes, 1 to 10)                                                                                                                                                                                                                                                                                                                                                                                                | 5 minutes, 1 minute       |
| Accounts      | OAuth app client ID                                         | Turns on the sign-in with the browser                                                                                                                                                                                                                                                                                                                                                                                                                     | empty                     |
| Accounts      | Ask for access to Projects                                  | Adds the project scope when you sign in or make a token, so the Projects button of a pull request works; sign in again after turning it on                                                                                                                                                                                                                                                                                                                | off                       |
| Shortcuts     | the keys                                                    | Every key of the app, read only, from the table the cheat sheet uses                                                                                                                                                                                                                                                                                                                                                                                      |                           |

The column of the selected commit has a button in the header (on at first, as on macOS). Its state is kept under `[window]` in the
settings file. On a window narrower than 1000 px the column starts hidden and opens over the graph; that choice is not saved.

Open at login holds the path of the program that wrote the entry, so turn it on from the installed app (`~/.local/bin/git-atlas`) and
not from a build in `target/`. The session starts it through systemd's autostart generator, as it does the other entries in that
folder. Whether the account is still signed in when it starts at login depends on the keyring being unlocked by then, which was not
checked. With no window no repository is watched, so the feed has none; the pull requests and the notifications go on.

Diff colours: nothing is picked at first, so a diff keeps the Omarchy theme's green and red (the macOS app's colours without a theme),
and a picker shows the colour its appearance has now. A pick applies to the appearance it was made for and replaces only that colour;
the line is drawn at the same strength as before (0.2 on a dark window and 0.22 on a light one, the number column at twice that).
They are kept under `[diff]` in the settings file, and "Reset the colours" removes them.

Author pictures: for each author the app asks `https://gravatar.com/avatar/<SHA-256 of the author's address, lower case>?s=<size>&d=404`.
Nothing can be registered on Gravatar for the noreply address GitHub puts on commits (`ID+login@users.noreply.github.com`), so for
that one the app asks `https://avatars.githubusercontent.com/u/ID?s=<size>` instead. The address itself never leaves the machine,
only that hash or account number and the size, with no cookie and no sign-in. Nothing is asked while the setting is off, and the
initials show instead. Pictures are kept in memory for the session only.

## The shell widgets

One widget per shell, all reading the same `feed.json` and asking the app for every change the same way. `tools/install-user.sh` installs
the one of the desktop it runs on (Omarchy, KDE, GNOME), unless it is given `--no-shell`.

- **Omarchy** (`shell/anoerak.git-atlas`, a plugin of the shell, Quickshell). In the bar it is the Git Atlas glyph (dim while the app is not
  running, bright with an amber dot and the number of things that need you), and while something runs a pill with the most urgent
  activity, its title scrolling when it is long, and the second one as an icon and a count. A click opens a card with the repository, a
  status line, the activities, and four tabs: Graph (the lanes, the branch labels), Changes (stage, unstage, a commit box with Amend),
  Pulls and Inbox (Done, Mute). Keys in the card: arrows or j and k to move, h and l or Tab to change tab, 1 to 4 for a tab, Space to
  stage or unstage, Return to open the row in Git Atlas, a and A to stage and unstage all, c for the commit box, d and m in the inbox, r
  for the next repository, Esc to close. A right click on a row, the Menu key or a dot opens the menu of that row, inside the card:
  a pull request has Open on GitHub, Show in Git Atlas, Copy Link and Copy Reference; an inbox thread Open on GitHub, Done, Mute and
  Copy Link; a commit Show in Graph, Copy Commit Hash and Copy Subject; a file Stage or Unstage (not in conflict), Show in Git Atlas
  and Copy Path. In a menu the arrows move, Return runs the entry, Esc or a click elsewhere closes it. What the app asks a question
  about (checkout, reset, discard) stays in the app's own menus. Copying uses `wl-copy`, which Omarchy has. A repository and branch name that is too long is cut in the middle, and rolls sideways while the
  pointer is over it, as the macOS notch does. Resting the pointer on a part of a row gives a tooltip: on a pull request row the checks
  icon (a tick, a cross or a ring of dots, as on macOS; its tooltip gives the state of the checks and of the review), the number (the repository), the title (the whole title, who opened it, when it was
  updated) and the repository with its author; on an inbox row the dot, the title and the reason; on a pill its icon, its count (files in
  conflict, or checks finished of all) and its text; the menu button, the Done and Mute buttons (with their keys) and the repository chip
  have one too. The pills of the activities (a rebase, checks running on a pull request) keep to the card
  in the same way, however long the title of the pull request is. A right click on the widget starts Git Atlas. `install.sh` copies the plugin into
  `~/.config/omarchy/plugins` and, the first time, puts it on the bar next to the clock; later runs leave the bar alone.
- **Plasma 6** (`shell/plasma/dev.gitatlas.widget`, Bazzite and Fedora KDE). A panel icon with the count, the text of the activity
  going on beside it (a panel on the side keeps the icon), and a popup with the same four tabs and the same actions, with the menu of a
  row on a right click or the Menu key. `shell/plasma/install.sh` uses `kpackagetool6`; adding it to a panel is Add Widgets in Plasma.
  The popup and the panel pill have an opaque ground from the theme, since the panel and its dialog are translucent, and every tone
  is moved from the theme's colour only as far as WCAG 2.1 asks on that ground (`contents/code/contrast.js`).
- **GNOME Shell** (`shell/gnome/git-atlas@gitatlas.dev`, Bazzite and Fedora Workstation, GNOME 45 to 50). An icon with the count in the top
  bar, the text of the activity going on beside it, and a menu with the same four tabs, where a right click on a row shows its entries.
  `shell/gnome/install.sh` copies it into `~/.local/share/gnome-shell/extensions`; GNOME finds a
  new extension at the next login, then `gnome-extensions enable git-atlas@gitatlas.dev`.

The Plasma widget and the GNOME extension do not have their own logic: `shell/build.sh` makes their packages from `Model.js` of the Omarchy
plugin (a copy for Plasma, a module for GNOME), so the three read the feed and build their commands the same way.

They read `feed.json` (the app writes it) and never write to it. All three read it the same way, through the same script in `Model.js`:
a regular file only, at most 4 MiB of it, and `sh` ends the read after two seconds, so a file of any size, a pipe or an endless device
is not a feed and cannot fill or hold up the shell; they need `sh`, `timeout` and `head`, which coreutils gives. What they change they ask of the running app with
`gapplication action dev.gitatlas.GitAtlas ...`, with the arguments passed as a list on Omarchy and GNOME and as one fully quoted line on
Plasma (its engine takes a line), never as text from the feed; the app starts through the D-Bus service file if it is not running, and
only acts on repositories it has open and files it has just read. Nothing in the feed is a secret: it holds file names and the latest
commit subjects of the open repositories, in a file only your user can read. The widgets hold no token and talk to no server: the app is
the only GitHub client, so a widget is as current as the app, and only while the app runs (Settings, General, Keep running keeps it
running with no window).

Settings, Notifications chooses where the app shows what needs you: the bar widget, the tray icon, system notifications, in any
combination.

```bash
shell/check.sh                  # the logic under node, the kit's validation, the card drawn offscreen, the install scripts, the Plasma and GNOME packages
shell/install.sh                # Omarchy: copies the plugin (--link to link the source instead) and puts it on the bar once
shell/plasma/install.sh         # Plasma 6
shell/gnome/install.sh          # GNOME Shell
tools/install-user.sh           # builds the app, installs it, the D-Bus service file, the icons and the widget of this desktop
```

Not checked: the Omarchy plugin in a running bar, and the card's real panel (it needs the layer shell, which an offscreen run does not
have). The GNOME extension has not run on GNOME at all: it is run under node over stand-ins for GNOME Shell's modules, which tests its logic and not
the shell. The Plasma widget has run on Plasma 6 on Bazzite, where the screenshots were taken; its tests load the QML over stand-ins for the
Plasma modules. The
Omarchy card was drawn offscreen in French, Russian and Finnish and switched from French to Japanese while it showed (`shell/check.sh`, the
"words" run). The Plasma and GNOME catalogs are put where those shells document that they look for them and are checked as files; whether
`i18n()` on Plasma and `gettext` on GNOME find them has not been seen on those desktops.

## Packaging

`packaging/arch/PKGBUILD` builds the checkout it sits in (`makepkg -si`); `packaging/fedora/git-atlas.spec` with
`packaging/fedora/build-rpm.sh` builds an RPM in a Fedora container, which is how it gets to Bazzite (`rpm-ostree install`). Both stage
the same files through `tools/install-files.sh`. `packaging/aur/PKGBUILD` builds the release tag from source for the AUR (not published yet; `packaging/aur/check.sh` keeps it in step with the first one). There is no Flatpak, on purpose: the program starts the user's own `git`, SSH agent
and assistant tools, and the widgets live outside a sandbox. `packaging/README.md` has the commands, what a package holds, and what was
and was not run: the Arch package was built here, and the RPM was built and installed in clean Fedora 43 and 45 containers here (aarch64);
neither was installed on a real machine. The Release workflow has built both for x86_64 on GitHub (the `linux-edge` release holds them), and both for aarch64 in a job of its own: the RPM first on 2026-12-30, the Arch package on 2027-01-01 (neither file was opened or installed). From the root, `make linux-packages` builds the Arch package and the Fedora 45 RPM. CI builds both for x86_64: on a pull request that
touches the packaging, and after a merge, when it replaces the `linux-edge` release with them (`packaging/README.md`).

## Updating

Git Atlas can look for a newer package itself (Settings, General, Updates: never, tell me, or download it; once a day, off until chosen, with
your GitHub account). It fetches the file, checks its size and SHA-256 against what GitHub lists for it, and shows the command to install it. It
never installs: that needs your password and a signature the app could check, and there is no signing key. A version is installed by that command,
by running `tools/install-user.sh` again, or by the package manager. Nothing is left
stale: the install updates the Omarchy plugin file by file and, when it changed a widget the shell already runs, restarts the shell with
Omarchy's own `omarchy-restart-shell` (a running shell keeps the QML files it loaded, and its plugin reload does not refresh a file that
another file imports, so only a new shell shows the update; with nothing changed nothing restarts, and `--no-restart` leaves the shell
running and says the command). A running Git Atlas notices that its file was replaced (Linux marks
the running binary as deleted). With no window open it starts the new version by itself, within about 35 seconds, in the same mode, which
brings the tray icon and the feed back as the new version's. With a window open it does not close anything: each window shows "Git Atlas
was updated. Restart to use the new version." with a Restart button, and `gapplication action dev.gitatlas.GitAtlas restart` does the same
from a terminal. The windows that were open come back. A debug build never does this by itself (a rebuild would restart every test run),
unless `GIT_ATLAS_WATCH_EXE=1` is set. Plasma keeps the widget it has loaded until its shell restarts, and GNOME Shell loads an extension
once per session; the install scripts say so.

## The tray icon

The app puts an icon in the tray of any desktop that has a StatusNotifier host (Omarchy's bar, Waybar, KDE, GNOME with the AppIndicator
extension). It is the Git Atlas icon, with an amber dot when something needs you; the tooltip says what, as the widget's tooltip does.
A click opens the app, a middle click the pull requests; the menu has Open, Pull requests, Inbox, Settings and Quit, and between
them the pull requests and inbox threads that need you (five of each at most), each with a submenu of what its row's menu offers in
the app: for a pull request Open on GitHub, Show in Git Atlas, Copy Link and Copy Reference, for a thread Open on GitHub, Done, Mute and
Copy Link. A pull request is listed when a review is asked of you, or when one of yours has failing checks or changes requested. It is written
with `gio` and needs no D-Bus crate, and Settings, Notifications, Tray icon turns it off at once. Plain GNOME shows no tray without the
AppIndicator extension; that is GNOME's choice, and the GNOME extension above is the way there.

## Contributing

[CONTRIBUTING.md](../../CONTRIBUTING.md) at the root has the branch, commit and pull request rules. For this app: `cargo fmt --all --check`, `cargo
clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` must pass (CI runs them), a text a person sees goes through
`tr()` and into the catalogs (`tools/i18n.sh update`, see Translations), and a change to what the app does is written in
[FEATURES.md](../../FEATURES.md) in the same pull request. A bug can be reported from the app itself (main menu, Report a Bug…). Run tests through `tools/private-keyring.sh`, which gives them a private session bus and keyring.

## Security

Report a vulnerability as [SECURITY.md](../../SECURITY.md) says, not in a public issue. The GitHub token is kept in the Secret Service of the session and written to no file (see
"A GitHub token can be saved" above); the feed the widgets read holds no token.

## License

MIT, in [LICENSE](../../LICENSE) at the root. The root README also has the author's request about the use of the code for training AI models;
it is a request and not a term of the licence.
