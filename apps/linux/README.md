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
Settings below). No commit diffs yet. A launcher entry and an icon.

## Layout

- `crates/atlas-core`: git logic, no UI, two dependencies (libc, to stop a whole process group, and notify, for inotify). The git runner (timeout, cancel, output cap),
  the readers (refs, log, status, graph rows with their lanes), ported from GitAtlasKit, and the repository watcher. Builds and tests without GTK, on any Unix system with git.
- `crates/atlas-gtk`: the `git-atlas` binary, GTK4 and libadwaita (libadwaita follows the system light or dark setting).
- `data/`: the `.desktop` launcher entry and the icon, both named by the app id `dev.gitatlas.GitAtlas`.
- `tools/install-user.sh`: builds and installs for the current user (`~/.local/bin`, `~/.local/share/applications`, no root).
- `design/research/`: research notes and `omarchy-check.sh`, a read only script to run on the Omarchy machine.

## Build and run

Needs Rust, git, and the GTK4 (4.14 or newer, for the path drawing) and libadwaita (1.6 or newer, which defines the CSS colour variables the theme following uses) development packages, libsoup 3 (the Gravatar lookups), and `glib-compile-resources`, which bundles the app's own icons into the binary (Arch: `pacman -S rust gtk4 libadwaita libsoup3`, the tool comes with glib2; Fedora: `dnf install rust cargo gtk4-devel libadwaita-devel libsoup3-devel glib2-devel`). At run time https needs glib-networking (it is installed with GTK on Arch and Fedora desktops); without it the pictures stay initials.

```bash
cargo test -p atlas-core          # the git logic, runs anywhere
cargo run -p atlas-gtk -- /path/to/repo
tools/install-user.sh             # installs with a launcher entry
```

The window follows the current Omarchy theme (palette and light or dark) and changes live when the theme is switched; without
Omarchy's state folder it takes the colours of the macOS app on libadwaita's backgrounds. One process and one window per repository. `git-atlas /path` opens that repository, or brings its window forward when it is already open
(a folder inside a repository counts as that repository). Started again without an argument it brings a window forward; started first
without one, it opens the current folder when that is a repository root, else it asks for one.

## Settings

The menu button in the header opens Settings (Ctrl+comma). They are kept in `$XDG_CONFIG_HOME/git-atlas/settings.ini` (usually
`~/.config/git-atlas/settings.ini`), apply to every window at once, and a window that is open follows a change without a restart.

| Setting | Does | Default |
|---|---|---|
| Remote branches, Tags, Stashes | Whether the graph reads and shows them | on |
| First-parent only | Hides commits that were merged in from other branches | off |
| Commits per page | The first read, and each press of "Show more commits" (50 to 5000) | 500 |
| Changed files | List or tree on the Changes page (its own button changes it too) | tree |
| Diff layout | What a diff opens in; the buttons in a diff's header change that one panel only | inline |
| Added lines, Removed lines | The colour of those lines, their number column and their sign, one pick for a light window and one for a dark one, with a sample of each and "Reset the colours" | the theme's green and red |
| Gravatar pictures | See below | on |

Diff colours: nothing is picked at first, so a diff keeps the Omarchy theme's green and red (the macOS app's colours without a theme),
and a picker shows the colour its appearance has now. A pick applies to the appearance it was made for and replaces only that colour;
the line is drawn at the same strength as before (0.2 on a dark window and 0.22 on a light one, the number column at twice that).
They are kept under `[diff]` in the settings file, and "Reset the colours" removes them.

Gravatar: for each author the app asks `https://gravatar.com/avatar/<SHA-256 of the author's address, lower case>?s=<size>&d=404`.
The address itself never leaves the machine, only that hash and the size, with no cookie and no sign-in. Nothing is asked while the
setting is off, and the initials show instead. Pictures are kept in memory for the session only.
