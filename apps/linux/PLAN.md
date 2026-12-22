# Git Atlas for Linux: plan

Written 2026-12-22. The macOS app (`../git-atlas-macos`, its `PLAN.md`) is the reference for what the product does; this file is only what is
different on Linux.

## Decisions

1. **Rust with GTK4 and libadwaita** (his choice, 2026-12-22, over a Swift core with a GTK window and over a TypeScript web window). The git and
   GitHub logic is therefore written again in Rust, ported from GitAtlasKit with the same format strings and rules. The VS Code extensions'
   TypeScript core stays the arbiter: parity tests will compare the Rust output with the extensions' own code, as the macOS tests do with
   `tools/dump-*.mts`, not with the Swift Kit.
2. **Arch first, and it has to work perfectly on Omarchy 4**, started from its launcher; Fedora second (his words, 2026-12-22).
3. **App id `dev.gitatlas.GitAtlas`**, the same as the macOS bundle id. It is the Wayland `app_id`, the name of the `.desktop` file and of the icon.
4. **Two crates.** `atlas-core` has no UI and no dependencies so it builds and tests anywhere (including this Mac); `atlas-gtk` is the window.
5. **No notch.** The nearest surfaces, checked on his machine with `design/research/omarchy-check.sh`: a Quickshell plugin (QML,
   `omarchy plugin add`) for the counts and a panel, freedesktop notifications (the name is on the bus), a tray icon (a StatusNotifierHost
   runs in the shell). Out of scope: Live Activities, widgets, Liquid Glass.
6. **Tokens go to the Secret Service, never to a file.** One runs on his Omarchy machine (gnome-keyring, `org.freedesktop.secrets`); whether it is
   unlocked at login was not checked. On a machine with none, the fallback is his decision.
7. **File names are snake_case** for Rust modules (the language requires it), kebab-case elsewhere.
8. **Two architectures.** His Omarchy machine is aarch64 (Arch Linux ARM, Omarchy on a Mac with Apple silicon), the usual Arch is
   x86_64. Packages must build for both; the L0 container run was x86_64 only.

## Milestones

- **L0, a thin proof (this session).** `atlas-core`: refs reader (branches with upstream and ahead or behind, remotes, tags, HEAD, merged flag),
  7 tests. `atlas-gtk`: a window with the three lists, an Open button, an empty state and an error state. Launcher entry, icon, and
  `tools/install-user.sh`.
- **L1, the core.** An async runner with timeout and cancellation (the L0 runner blocks the UI thread), status, log and graph rows with the
  lane layout, a repository watcher (inotify), parity tests against the extensions.
- **L2, the window.** Sidebar (repositories, branches), the graph drawn with GtkSnapshot, Changes and the diff view, the commit box.
- **L3, GitHub.** Client, Secret Service token store, pull request lists and inbox with the same polling rules as macOS (ETag,
  `x-poll-interval`), device flow and the SSO action. One host signed in at a time, as on macOS.
- **L4, the Omarchy surface.** The Quickshell plugin and its feed, notifications, theme following (read `colors.toml`, inject CSS).
- **L5, write actions** as on macOS: stage, commit, branches, merge, rebase, release notes, where did this go; Copilot commit messages
  through the `copilot` command line tool.
- **L6, packaging.** A `PKGBUILD` for Arch (binary and source variants), an RPM and a Flatpak for Fedora, the same icon set as macOS in
  hicolor sizes, a metainfo file.

## Not decided or not verified

- What `design/research/LINUX.md` section 1b lists as still open: what the theme hook receives, whether a theme switch changes gsettings, the
  plugin interface (placement, talking to an outside process), whether the keyring is unlocked at login. The rest was read on his machine.
- Verified on his machine: the Omarchy launcher lists and starts an app installed in `~/.local/share/applications`.
- The window was looked at on X11 in a container. He ran it on Hyprland (it opens and lists a repository's refs); I have not seen it there.
- Light and dark: his machine has `color-scheme` set to `prefer-dark`, so libadwaita comes up dark; whether a theme switch changes
  it is not checked, so the palette-following in L4 may still be needed.

