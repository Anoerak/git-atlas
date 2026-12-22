# Git Atlas for Linux: research

Written 2026-12-22 for the first Linux session. Arch first and it must work perfectly on Omarchy; Fedora second. Facts are labelled
**verified** (read on a page or in the code, source named), **secondary** (a third party article or a model summary of a page) or
**unverified** (nothing found). Section 1b was read on his own Omarchy machine (`omarchy-check.sh`, run 2026-12-22, labelled **machine**) and corrects section 1
where they differ; it is the only part read from a running system.

## 1. What Omarchy ships

Latest release on the project's releases page: **v4.6.1** (marked Latest, dated "10 Dec", the year is not shown), 4.6.0 on 5 Dec, 4.5.0 on 5 Nov
(verified, github.com/omacom/omarchy/releases). Omarchy 4 ("Quattro") is the rewrite of the desktop around one shell; 4.0.0 shipped 2026-08-14
(secondary: starryhope.com article and the pull request basecamp/omarchy#6231).

| Part | Omarchy 4 | Status |
|---|---|---|
| Compositor | Hyprland, configured in Lua since 4 | secondary |
| Shell | One Quickshell process, `omarchy-shell`: bar, launcher, notifications, OSDs, control panels, lock screen, polkit agent, all as plugins | verified (omarchy.org/manual/shell-plugins) and secondary |
| Gone since 4 | Waybar, Walker, Mako, SwayOSD, hyprlock, hypridle, swaybg, polkit-gnome | secondary (pull request) |
| Terminal | Foot per the 4.0 pull request; the current manual was not checked | unverified for 4.6 |
| Notification daemon | A native one in the shell (`omarchy.notifications`). Whether it implements `org.freedesktop.Notifications`, so `notify-send` and libnotify work, is not stated on the manual pages; the name is on the session bus on his machine, owner not checked (1b) | machine |
| Launcher | Native, with live app icon indexing. Which `.desktop` folders it reads is not stated; `~/.local/share/applications` too, verified by an install (5) | machine |
| Tray | A system tray widget exists in the bar. A StatusNotifierWatcher and a Host owned by the shell run on his machine (1b) | machine |
| Wayland only | His session is Wayland on Hyprland 0.57.2; XWayland was not checked (1b) | machine |

**Plugins** (verified, omarchy.org/manual/shell-plugins). Plugins are QML. Kinds: `bar-widget`, `panel` (a floating window), `overlay`
(fullscreen), `menu`, `service` (headless), `bar` (a whole replacement bar). A plugin is a git repository with `manifest.json` at its root
(`schemaVersion: 1`, `id`, `name`, `version`, `kinds`, `entryPoints`, one QML file per kind). Install: `omarchy plugin add <git-url> --enable`;
it clones, validates, refuses a duplicate id and moves the folder to `~/.config/omarchy/plugins/<id>/`. Enabled plugins are listed in
`~/.config/omarchy/shell.json`. It runs no install hook. Plugin code is not sandboxed. Not stated: top centre placement, talking to an outside
process (D-Bus, socket, IPC command), reading a settings file of its own. Quickshell itself can run processes, read files and serve a socket, so
those are probably possible, but that is a guess to check.

**Theming** (verified, omarchy.org/manual/making-your-own-theme). A theme's palette is `colors.toml` (keys include `background`, `foreground`,
`accent`, `red`, `color0` to `color15`). Built-in themes are copied from `/usr/share/omarchy/themes`, user themes live in
`~/.config/omarchy/themes`, per-app templates in `~/.config/omarchy/themed/<config>.tpl` are regenerated on every theme switch. Qt apps are
themed through qtengine (4.6.0-rc2 notes). Not stated: GTK theme, `gsettings` colour scheme, libadwaita colours, where the generated palette of the
current theme can be read, a hook or signal when the theme changes (an older skill file for Omarchy 3 names `~/.config/omarchy/hooks/theme-set`
with the theme name as `$1`; unverified for 4).

**Packages** (verified, omarchy.org/manual/other-packages and security). `omarchy pkg add <name>` and `omarchy pkg drop <name>` for the
official repositories, AUR through the menu Install > AUR, "not vetted", and the base install uses no AUR package. Flatpak is not mentioned
anywhere. In 4.0.4 a pacman hook blocks `sudo pacman -Syu` and asks for `omarchy update` (secondary). A package built for Arch is a normal
`PKGBUILD`; to reach Omarchy users it goes to the AUR or a plain `pacman -U` of a package file.

**Secrets**: no page names gnome-keyring or any Secret Service provider as installed or unlocked at login. The only hint is the 4.0 pull
request pinning Chromium to the gnome-libsecret password store (secondary). The token store design depends on this, so it was the first thing the
check script asked: a Secret Service runs on his machine (1b).

## 1b. Read on his machine (2026-12-22)

| Item | Result |
|---|---|
| System | Arch Linux ARM, **aarch64**, rolling. The package list has `omarchy-mac`, `omarchy-mac-boot` and `omarchy-aurora-firmware`, so this is Omarchy on a Mac with Apple silicon (an inference from the package names). Packages must build for aarch64 as well as x86_64; the container run below was x86_64. |
| Omarchy | `omarchy 4.6.1-1` and `omarchy-settings 4.6.1-1` from pacman. `omarchy --version` is not a command, use `pacman -Q omarchy`. |
| Session | Wayland, Hyprland 0.57.2. |
| Shell | `quickshell -n -p /usr/share/omarchy/shell` is running (quickshell 0.3.2, qt6-base 6.12.1). The shell's source sits in `/usr/share/omarchy/shell`, so the plugin interface can be read there. |
| Toolkits | gtk4 4.24.2, libadwaita 1.10.0 (the same as the container), gtk4-layer-shell 1.3.0, libsecret 0.21.8.2, gnome-keyring 51.1 and libnotify 0.8.9 are installed. |
| Notifications | `org.freedesktop.Notifications` is on the session bus, so libnotify and `notify-send` have a daemon. Its owner process was not checked (probably the shell). |
| Tray | `org.kde.StatusNotifierWatcher` is there and a StatusNotifierHost is owned by the quickshell process: a tray icon (StatusNotifierItem) will show in the bar. |
| Secrets | `org.freedesktop.secrets`, `org.gnome.keyring` and `org.freedesktop.impl.portal.Secret` are on the bus: a Secret Service exists, so tokens go to libsecret. Whether it is unlocked at login was not checked. |
| Theme | gsettings `color-scheme` is `prefer-dark`, `gtk-theme` `Adwaita-dark`, `icon-theme` `Adwaita`: a libadwaita window comes up dark with no work. Whether a theme switch changes them was not checked. `~/.config/omarchy/hooks/theme-set.d` exists, so hooks in 4.x are folders of scripts; what they receive was not checked. |
| Plugins | `~/.config/omarchy/plugins` holds one plugin; `shell.json`, `themed` and `themes` exist next to it. |
| Launcher | `~/.local/share/applications` holds the web apps Omarchy installed, and `/usr/share/applications` has 82 entries. The launcher lists and starts an app installed there (verified by his install, section 5). |
| Packaging | Flatpak 1.18.6 with its portal, and `yay`, are installed. |
| Toolchains | `cargo` and `rustc` in `/usr/bin` (pacman), Python 3, Node through mise. No Swift, no Go. `tools/install-user.sh` can run there as it is if gcc and pkgconf are present (not checked). |

Still open: what the theme hook receives and whether a theme switch changes gsettings, the plugin interface (placement, talking to an
outside process), the owner of the Notifications name, whether the keyring is unlocked at login. All of them can be read on his machine from
`/usr/share/omarchy` when the Omarchy surface (L4) starts.

## 2. What of GitAtlasKit is portable

Read from the sources in `Tools/git-atlas-macos/GitAtlasKit` (read only). About 6,000 lines in `Core`, 1,800 in `GitHub`, 760 in `Views`.

- **Portable as it is (about 91% of the lines):** `Core` and `GitHub` import only Foundation, apart from the files below. The git runner is
  `Process` with pipes, async through continuations: it exists in swift-corelibs-foundation, though behaviours (thread of the termination handler,
  `readabilityHandler`, SIGPIPE) must be run on Linux, not assumed. Regex literals and `NSRegularExpression` (18 uses) are available.
- **Stays on macOS:** `Views/` (SwiftUI, WidgetKit, ActivityKit, AppKit: graph lane drawing, widgets, colours). The lane geometry is plain math
  and could be moved to `Core`; the drawing is not portable.
- **Needs a Linux version:**
  - `GitHub/token-store.swift` uses the Keychain (`Security`): a protocol with a libsecret implementation (or an encrypted file if the check
    shows no Secret Service).
  - `Core/Watch/repo-watcher.swift` uses FSEvents (`CoreServices`): inotify on Linux.
  - `Core/Read/avatar-key.swift` and `GitHub/avatar.swift` use CryptoKit SHA256: swift-crypto has the same API.
  - Four files use `URLSession` (`github-client`, `device-flow`, `avatar`, `github-transport`): on Linux it needs `import FoundationNetworking`
    under `#if canImport(FoundationNetworking)`.
  - `GitRunner` defaults to `/usr/bin/git`: fine on Arch and Fedora, but resolving `git` from PATH is safer.
- **Package.swift:** `swift-tools-version: 6.2` and `platforms: [.macOS("27.0")]`. The platform list is ignored on Linux, but a Swift 6.2 or newer
  toolchain is needed, and the `Views` code must be split into its own target so a Linux build does not compile it.
- **Tests:** 44 test files, Swift Testing, run on Linux too. The parity tests need `node` and the extensions' source (a path in the
  environment). Keychain and FSEvents tests need guards. `FixtureRepo` needs only git.
- **Not run yet:** nothing above was compiled on Linux. It needs a Linux Swift toolchain: swift.org publishes 6.3 and 6.3.2 for Fedora, Ubuntu
  and others (secondary); Arch has `swift-bin` in the AUR (a repackaged Fedora build, seen at 6.0.3 and 6.1.2, so possibly too old for tools 6.2) or
  `swift-language` built from source. On this Mac, OrbStack and Docker are installed (arm64) with no Swift image.

## 3. Stack options

Judged on Omarchy fit, launcher integration, notifications and tray, reuse of the Kit and its parity tests, packaging.

**A. Swift: the Kit's Core and GitHub on Linux, a GTK4 and libadwaita window with adwaita-swift.** One logic base for both systems, the
parity tests keep running. adwaita-swift (Aparoksha) is declarative like SwiftUI and was active in 2026 (a GNOME 50 update on 2026-05-30, a commit
on 2026-07-14); it is small and young (secondary). Users do not need Swift: a release binary built with the static Swift library, packaged as
a `-bin` PKGBUILD (Arch) and an RPM or Flatpak (Fedora). Needs Swift only on the build machine. Risks: young bindings, Foundation differences,
Swift toolchain availability on Arch for building.

**B. Rust with GTK4 and libadwaita (gtk-rs, relm4).** The most standard stack on Arch and Fedora, mature bindings, trivial packaging, no
runtime beyond GTK. But the git, GitHub and graph logic (about 7,800 lines of Swift) is written again in Rust, with a new parity harness against
the extensions, and the two apps then drift. He already writes Rust (the central data server).

**C. The extensions' TypeScript core and web UI in a Tauri (WebKitGTK) window.** The least work for the git features, the UI exists. But it
looks like a web page, pulls in WebKitGTK, and follows an Omarchy theme only through CSS variables read from `colors.toml`. It also splits from
the macOS code, like B.

**Surfaces for any option.** There is no notch. The nearest things, none of them verified on Omarchy 4 yet:
1. A Quickshell plugin (QML, from a git repository, `omarchy plugin add`) with a `bar-widget` for the counts and a `panel` for the list. It is
   themed by the shell itself, but only works on Omarchy (Quickshell is also in Fedora's repositories at 0.2.1 and in Arch extra at 0.3.1). It gets its data from the
   app through a JSON file or socket.
2. Notifications through `org.freedesktop.Notifications` (libnotify), if the Omarchy daemon implements it.
3. A tray icon (StatusNotifierItem) for other desktops.
Out of scope: Live Activities, widgets, Liquid Glass, Control Center controls.

**Launcher.** A `.desktop` file in `~/.local/share/applications` (user install) or `/usr/share/applications` (package), an icon in the hicolor theme,
`StartupWMClass` equal to the app id. Which folders the Omarchy launcher indexes is unverified.

## 4. Decision

**Option B, Rust with GTK4 and libadwaita**, chosen by him on 2026-12-22 (my recommendation had been A). Consequences: the git and GitHub logic is
ported from GitAtlasKit into Rust, with the extensions' TypeScript core as the arbiter for parity tests. Nothing in the macOS Kit has to change
for Linux; section 2 stays as the list of what the Swift code depends on, useful when porting a file. The Quickshell plugin comes after the
window, not before.

## 5. What was run (2026-12-22)

Environment: an Arch Linux container (the official `archlinux` image, x86_64, run through OrbStack on an Apple silicon Mac), packages from
Arch's repositories on that day: rust 1.100.1, gtk4 4.24.2, libadwaita 1.10.0, git 2.98.0. pacman needed `--disable-sandbox` in the container
(its download sandbox fails under emulation).

- `atlas-core` tests: 7 pass on macOS (git 2.56.1) and 7 pass on Arch (git 2.98.0).
- `atlas-gtk`: compiled in release mode on Arch with no warnings, in 3 min 11 s from a cold cargo cache.
- `desktop-file-validate`: the launcher entry is valid. `tools/install-user.sh`: installed the binary, the entry (with the full path in
  `Exec`) and the icon under `~/.local`. `gtk4-launch dev.gitatlas.GitAtlas` started the app through that entry.
- Screenshots on a virtual X server with the cairo renderer: the branch list in light and in dark (`ADW_DEBUG_COLOR_SCHEME=prefer-dark`), the
  empty state, and the "not a git repository" state. The data matched the demo repository (current branch, one ahead of origin/main, a merged
  branch, a remote without `origin/HEAD`, two tags with the same peeled hash).

**On his Omarchy machine (aarch64, Omarchy 4.6.1, Hyprland), his report:** the text bundle recreated the project and every checksum matched,
`tools/install-user.sh` built and installed it with cargo, the Omarchy launcher lists Git Atlas and starts it, and opening a repository shows
its branches, remotes and tags. I did not see it. So the launcher indexes `~/.local/share/applications`, and the aarch64 build works. (The
first transfer, a zip, arrived damaged: the checksums differed. A plain text script survived.)

**Not seen by me or not run:** the window on Hyprland (his report only), the icon in a task switcher, the Open button's folder dialog, Fedora.

## 6. Sources

- https://github.com/omacom/omarchy/releases
- https://omarchy.org/manual/shell-plugins/
- https://omarchy.org/manual/making-your-own-theme/
- https://omarchy.org/manual/other-packages/
- https://omarchy.org/manual/security/
- https://github.com/basecamp/omarchy/pull/6231
- https://www.starryhope.com/linux/what-is-omarchy/
- https://swift.org/blog/adwaita-swift/ and https://codeberg.org/aparoksha/adwaita-swift
- https://www.swift.org/install/linux/fedora/39 and https://wiki.archlinux.org/title/Swift
- https://archlinux.org/packages/extra/x86_64/quickshell/ and https://packages.fedoraproject.org/pkgs/quickshell/quickshell/
