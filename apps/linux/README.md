# Git Atlas for Linux

The Linux version of Git Atlas and PR Overview, next to the macOS app in `../macos`. Arch first, and it has to work perfectly on
Omarchy, started from the launcher like any app. Fedora second. [PLAN.md](PLAN.md) has the decisions and the milestones,
[design/research/LINUX.md](design/research/LINUX.md) what Omarchy ships and what is still unverified.

**Status: early, not the app.** A window that shows the first 100 commits of one repository as a graph table ("Show more commits" adds
500): lanes and nodes, branch, tag and stash badges, author, hash and age, and the uncommitted row first, in the colours of the current
Omarchy theme. A sidebar lists the branches, remotes, tags and stashes; pressing one shows its commit, and a branch can be kept in
focus so that the rest of the graph fades. The lanes and the focus are compared with the VS Code extension's own code. The window
follows the repository: it reads it again about 0.3 s after a file, a commit or a branch changes. The Changes page lists the files that
differ in four groups (conflicts, staged, changes, untracked) as a folder tree or a flat list, and a panel under it shows the diff of
the file you open, inline or side by side, and stays on that file as the repository changes. Files are staged and unstaged (a button
on a row, "Stage all" on a group, S and U on the list) and committed from a box under the list, with Amend and the message of a hook
that refused; a merge, rebase, cherry-pick or revert that stopped shows a note in its place. The header carries one status line
(repository, branch and how far it is from its remote, what git is in the middle of, the changes, the age of the last fetch). Without an
Omarchy theme the window takes the colours of the macOS app. Commit authors have their Gravatar picture, over their initials (see
Settings below). The graph locks a commit (the head one at first) and a column on its right shows the message, the author with the
date, the parents and the files of that commit as a folder tree or a list; a file opens its diff against the first parent in a panel
under the graph. In the graph, the pull request lists, the inbox, the Changes list and the file lists a press on a row, or Return on the
highlighted one, locks it: the locked row keeps a border and its details (or its diff) stay, while the pointer and the arrow keys only
move a highlight. A GitHub token can be saved: the main menu has "GitHub account", where a token and a host are checked with GitHub and kept
in the Secret Service of the session (never in a file), picked up again at the next start, and removed by Sign out. With the client ID
of an OAuth app that has the device flow on (a row in Settings), the dialog also offers to sign in with the browser: it shows a code to
type on the host, and the token comes back as an ordinary OAuth token. When GitHub says a token needs authorising for single sign-on,
the pull requests page and the main menu offer "Authorize token for SSO". Once
signed in, the pull requests are read in the background (every five minutes by default, one to thirty in Settings). As in the macOS app
they are not a window of their own: the sidebar of every repository window, and of the window that asks for a repository, starts with
the four lists (needs you, mine, drafts, all open, Ctrl+1 for the first) and the inbox (Ctrl+2), each with its count, above the pages
and the refs of the repository (Graph is Ctrl+3, Changes Ctrl+4). A list shows the pull requests grouped by section, a state icon, the checks and the age on each row, a
filter bar and a search, and the header's status line starts with the counts. The inbox (Ctrl+2): the notifications read every minute by default, in three tabs (unread, all by day, participating) with filters and a
search; a thread is opened, finished (D) or muted (M), and the unread count shows beside the lists. A column at the right of both
tables shows the locked pull request: the table's line at once, then what GitHub says (the reviewers still waited for, each check with
its time, the files as a tree or a list), with Open on GitHub, Show in Graph and Copy Link. Every shortcut is in one list, the cheat sheet: Ctrl+? , Keyboard Shortcuts in the main menu, or the Shortcuts pane of Settings. The
panels have keys: Ctrl+B or F9 for the sidebar, Ctrl+I for the details beside the list (commit, pull request or thread), Ctrl+J for the
diff or conversation under it, and Ctrl+M for the commit message box, from any page. A key shows the panel and puts the keyboard in it;
pressed again with the keyboard inside, it hides the panel and goes back to the list. The app writes a small feed of what needs you and of the state of its open repositories to `feed.json` in its state folder
(`~/.local/state/git-atlas/`), for the Omarchy shell to read; it holds no token. The Omarchy shell widget in `shell/` reads it: in the bar
the count of what needs you, and while something runs a pill with the live activity (a stopped rebase or merge, a push, checks, a merge,
a review asked); a click opens a card with the graph, the changes with a commit box, the pull requests and the inbox, and every change it
makes goes through the app. A launcher entry and an icon.

## Layout

- `crates/atlas-core`: git logic, no UI, two dependencies (libc, to stop a whole process group, and notify, for inotify). The git runner (timeout, cancel, output cap),
  the readers (refs, log, status, graph rows with their lanes), ported from GitAtlasKit, and the repository watcher. Builds and tests without GTK, on any Unix system with git.
- `crates/atlas-github`: the GitHub client, no UI and no network code of its own (a transport trait; two dependencies besides `atlas-core`, serde_json and html5ever). Hosts and
  endpoints, GraphQL and REST with the retries, waits, ETag and paging of the macOS app, the token check, the pull request search and its
  mapping, the token store trait, signing in (with a token or the device flow), restoring a sign-in and signing out, the pull request sections, state, filters,
  repository labels and remote addresses, the notifications (mapping, views, day groups, polling with the ETag, read, done and mute),
  the detail of one pull request (reviewers, checks, files), its conversation (comments, reviews, threads, the merge box), with GitHub's
  cleaned HTML read into blocks, and the patch of each file.
- `crates/atlas-gtk`: the `git-atlas` binary, GTK4 and libadwaita (libadwaita follows the system light or dark setting).
- `data/`: the `.desktop` launcher entry, the D-Bus service file that lets a call from the shell start the app, and the icon, all named by
  the app id `dev.gitatlas.GitAtlas`.
- `shell/`: the plugin for the Omarchy shell (`anoerak.git-atlas`, QML and one script of logic), `check.sh` for its checks and `install.sh`
  to link it into `~/.config/omarchy/plugins`. See "The Omarchy shell widget" below.
- `tools/private-keyring.sh`: runs a command on a private session bus with a keyring of its own, for the tests of the token store. The bus
  starts the secrets service and nothing else from `/usr/share/dbus-1/services`: the desktop portal and its file chooser are out of reach
  of a test, so a test cannot start the desktop's own programs.
- `tools/dump-pull-detail.mts`: prints how the extension's mapper reads the stand-in server's pull request details and some odd nodes, for the
  parity test (read only, needs node).
- `tools/dump-pull-conversation.mts`: the same for the conversations (read only, needs node).
- `tools/dump-notification-text.mts`: prints the words and filters of the extension notification code, for the parity tests (read only, needs node).
- `tools/install-user.sh`: builds and installs for the current user (`~/.local/bin`, `~/.local/share/applications`, no root).
- `design/research/`: research notes and `omarchy-check.sh`, a read only script to run on the Omarchy machine.

## Build and run

Needs Rust, git, and the GTK4 (4.14 or newer, for the path drawing) and libadwaita (1.8 or newer: the keyboard shortcuts dialog is new in 1.8, and 1.6 defines the CSS colour variables the theme following uses) development packages, libsoup 3 (Gravatar and GitHub), libsecret (the token store) and `glib-compile-resources`, which bundles the app's own icons into the binary (Arch: `pacman -S rust gtk4 libadwaita libsoup3 libsecret`, the tool comes with glib2; Fedora: `dnf install rust cargo gtk4-devel libadwaita-devel libsoup3-devel libsecret-devel glib2-devel`). At run time https needs glib-networking (it is installed with GTK on Arch and Fedora desktops); without it the pictures stay initials. A token needs a Secret Service on the session bus (gnome-keyring on Omarchy); without one the sign-in says so and nothing is kept.

```bash
cargo test -p atlas-core          # the git logic, runs anywhere
cargo run -p atlas-gtk -- /path/to/repo
tools/install-user.sh             # installs with a launcher entry
tools/private-keyring.sh cargo test -p atlas-gtk github::secret -- --include-ignored   # the keyring tests, on a private keyring
```

The window follows the current Omarchy theme (palette and light or dark) and changes live when the theme is switched; without
Omarchy's state folder it takes the colours of the macOS app on libadwaita's backgrounds. One process and one window per repository. `git-atlas /path` opens that repository, or brings its window forward when it is already open
(a folder inside a repository counts as that repository). Started again without an argument it brings a window forward; started first
without one, it opens the repositories that were open before and the current folder when that is a repository root, and with none of
them it asks for a folder. The repositories that have a window are kept in `$XDG_STATE_HOME/git-atlas/session` (usually
`~/.local/state/git-atlas/session`): closing a window takes its repository out of the list while another one is open, the last one closed
stays, and Quit (Ctrl+Q, or in the main menu) keeps all of them. A folder that is no longer a repository is dropped at the next start.

The app ends with its last window, unless Settings, General has "Keep running when the last window closes" on. `git-atlas --background`
starts without a window and restores nothing; it stays up until Quit, or until a window has been opened and closed (then that setting
decides), and a second `--background` while it runs does nothing. Quit ends the app even when it is kept running, and so do SIGTERM,
SIGINT and SIGHUP: the feed then says `running: false` and the open repositories are kept. With no window, `gapplication action
dev.gitatlas.GitAtlas quit` ends it, and `git-atlas` again brings a window back.

Notices: with Settings, Notifications, Send notifications on (it is at first), the app hands a banner to GLib, which gives it to the
desktop's notification service (the Omarchy shell's own daemon takes it, with its buttons). Four things send one: a merge, rebase,
cherry-pick or revert that stops with files in conflict, a review asked of you, the checks of a pull request of yours turning failing,
and a pull request of yours that was merged. None is sent while a Git Atlas window has the focus, and the first read after a start or a
sign-in only remembers what is there. A click on a banner shows the Changes page of the repository, or the pull request locked in the
list that holds it (its page on GitHub when no list does, as for a merged one); the buttons open the editor (`code <folder>`, which
needs VS Code's command in the PATH), the graph, GitHub or the checks. They work with no window open when the app is kept running. A
push that finishes is not announced, and the macOS app does not announce it either.

## Settings

The menu button in the header opens Settings (Ctrl+comma). They are kept in `$XDG_CONFIG_HOME/git-atlas/settings.ini` (usually
`~/.config/git-atlas/settings.ini`), apply to every window at once, and a window that is open follows a change without a restart.

The window is laid out as the macOS app's: a sidebar of panes on the left, the chosen pane on the right. The arrows in the sidebar switch
the pane at once, Tab goes from the sidebar into the pane and back, and Escape closes the window. Under about 500 px wide the sidebar and the
pane take turns (Return or a click opens a pane, Escape goes back to the list). A pane is there when it has rows, so the macOS pane
Repositories is not drawn empty; it comes with the work that fills it.

| Pane | Setting | Does | Default |
|---|---|---|---|
| General | Gravatar pictures | See below | on |
| General | Keep running when the last window closes | The pull requests, notifications and feed stay current with no window; see above | off |
| General | Open at login | Writes `~/.config/autostart/dev.gitatlas.GitAtlas.desktop` with `--background`, or removes it. The switch shows whether that file is there and enabled, so it follows a file changed by hand | off |
| Notch | Show live activities | Whether the feed carries the live activities, which the shell widget shows in the bar | on |
| Notch | the five kinds | A stopped rebase, merge or cherry-pick; a push in progress; checks running on my pull requests; a merged pull request and a review requested (those two show for 6 seconds). Greyed out while the master switch is off, and they keep their choice | all on |
| Notifications | Send notifications | The banners of the notices above | on |
| Git | Diff layout | What a diff opens in; the buttons in a diff's header change that one panel only | inline |
| Git | Added lines, Removed lines | The colour of those lines, their number column and their sign, one pick for a light window and one for a dark one, with a sample of each and "Reset the colours" | the theme's green and red |
| Git | Remote branches, Tags, Stashes | Whether the graph reads and shows them | on |
| Git | First-parent only | Hides commits that were merged in from other branches | off |
| Git | Commits per page | The first read, and each press of "Show more commits" (50 to 5000) | 500 |
| Git | Changed files | List or tree on the Changes page (its own button changes it too) | tree |
| Accounts | GitHub account | The account page of the sign-in dialog (who, host, when the token ends, the single sign-on link, Sign out); signed out, "Sign in..." opens the dialog | signed out |
| Accounts | Refresh pull requests, Refresh notifications | How often GitHub is asked again (1 to 30 minutes, 1 to 10) | 5 minutes, 1 minute |
| Accounts | OAuth app client ID | Turns on the sign-in with the browser | empty |
| Shortcuts | the keys | Every key of the app, read only, from the table the cheat sheet uses | |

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

Gravatar: for each author the app asks `https://gravatar.com/avatar/<SHA-256 of the author's address, lower case>?s=<size>&d=404`.
The address itself never leaves the machine, only that hash and the size, with no cookie and no sign-in. Nothing is asked while the
setting is off, and the initials show instead. Pictures are kept in memory for the session only.

## The Omarchy shell widget

`shell/anoerak.git-atlas` is a plugin for the Omarchy shell (Quickshell), the Linux counterpart of the macOS notch. In the bar it is the
Git Atlas glyph (dim while the app is not running, bright with an amber dot and the number of things that need you), and while something
runs a pill with the most urgent activity, its title scrolling when it is long, and the second one as an icon and a count. A click opens a
card with the repository, a status line, the activities, and four tabs: Graph, Changes (stage, unstage, a commit box with Amend), Pulls
and Inbox (Done, Mute). Keys in the card: arrows or j and k to move, h and l or Tab to change tab, 1 to 4 for a tab, Space to stage or
unstage, Return to open the row in Git Atlas, a and A to stage and unstage all, c for the commit box, d and m in the inbox, r for the next
repository, Esc to close. A right click on the widget starts Git Atlas.

It reads `feed.json` (the app writes it) and never writes to it. What it changes it asks of the running app with
`gapplication action dev.gitatlas.GitAtlas ...`, with the arguments passed as a list, never through a shell; the app starts through the
D-Bus service file if it is not running, and only acts on repositories it has open and files it has just read. Nothing in it is a secret:
the feed holds file names and the latest commit subjects of the open repositories, in a file only your user can read.

```bash
shell/check.sh        # the logic under node, the kit's validation, and the card and its panel drawn offscreen
shell/install.sh      # links the plugin into ~/.config/omarchy/plugins and prints the line that puts it on the bar
tools/install-user.sh # also installs the D-Bus service file, so that the shell can start the app
```

Not checked: the plugin in a running bar, and the card's real panel (it needs the layer shell, which an offscreen run does not have). The
plugin's text is in English only. It exists for the Omarchy shell; other desktops have the same feed, the notices and the app's actions,
and no widget yet.
