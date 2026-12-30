# Git Atlas for Linux: research

Written 2026-12-22 for the first Linux session. Arch first and it must work perfectly on Omarchy; Fedora second. Facts are labelled
**verified** (read on a page or in the code, source named), **secondary** (a third party article or a model summary of a page) or
**unverified** (nothing found). Section 1b was read on the author's own Omarchy machine (`omarchy-check.sh`, run 2026-12-22, labelled **machine**) and corrects section 1
where they differ; it is the only part read from a running system.

## 1. What Omarchy ships

Latest release on the project's releases page: **v4.6.1** (marked Latest, dated "10 Dec", the year is not shown), 4.6.0 on 5 Dec, 4.5.0 on 5 Nov
(verified, github.com/omacom/omarchy/releases). Omarchy 4 ("Quattro") is the rewrite of the desktop around one shell; 4.0.0 shipped 2026-08-14
(secondary: starryhope.com article and the pull request basecamp/omarchy#6231).

| Part                | Omarchy 4                                                                                                                                                                                                                                                 | Status                                                    |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| Compositor          | Hyprland, configured in Lua since 4                                                                                                                                                                                                                       | secondary                                                 |
| Shell               | One Quickshell process, `omarchy-shell`: bar, launcher, notifications, OSDs, control panels, lock screen, polkit agent, all as plugins                                                                                                                    | verified (omarchy.org/manual/shell-plugins) and secondary |
| Gone since 4        | Waybar, Walker, Mako, SwayOSD, hyprlock, hypridle, swaybg, polkit-gnome                                                                                                                                                                                   | secondary (pull request)                                  |
| Terminal            | Foot per the 4.0 pull request; the current manual was not checked                                                                                                                                                                                         | unverified for 4.6                                        |
| Notification daemon | A native one in the shell (`omarchy.notifications`). Whether it implements `org.freedesktop.Notifications`, so `notify-send` and libnotify work, is not stated on the manual pages; the name is on the session bus on the author's machine, owner not checked (1b) | machine                                                   |
| Launcher            | Native, with live app icon indexing. Which `.desktop` folders it reads is not stated; `~/.local/share/applications` too, verified by an install (5)                                                                                                       | machine                                                   |
| Tray                | A system tray widget exists in the bar. A StatusNotifierWatcher and a Host owned by the shell run on the author's machine (1b)                                                                                                                                     | machine                                                   |
| Wayland only        | The author's session is Wayland on Hyprland 0.57.2; XWayland was not checked (1b)                                                                                                                                                                                  | machine                                                   |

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
check script asked: a Secret Service runs on the author's machine (1b).

## 1b. Read on the author's machine (2026-12-22)

| Item                     | Result                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| System                   | Arch Linux ARM, **aarch64**, rolling. The package list has `omarchy-mac`, `omarchy-mac-boot` and `omarchy-aurora-firmware`, so this is Omarchy on a Mac with Apple silicon (an inference from the package names). Packages must build for aarch64 as well as x86_64; the container run below was x86_64.                                                                                                                                                                                                                                                                                                                                                                              |
| Omarchy                  | `omarchy 4.6.1-1` and `omarchy-settings 4.6.1-1` from pacman. `omarchy --version` is not a command, use `pacman -Q omarchy`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Session                  | Wayland, Hyprland 0.57.2. Git Atlas runs as a native Wayland client (`hyprctl clients -j`: `xwayland` false).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Hyprland config          | Lua. `hyprctl dispatch focuswindow address:X` fails with a Lua error; `hyprctl dispatch "hl.dsp.focus({ window = \"address:X\" })"` works. `misc:focus_on_activate` is true (`hyprctl getoption`). A program starts on another workspace without switching to it with `hyprctl dispatch "hl.dsp.exec_cmd(\"<command>\", { workspace = \"9 silent\" })"` (run on the author's machine).                                                                                                                                                                                                                                                                                                         |
| File chooser             | The portal chooser is Omarchy's own, Folio (window class `folio-chooser`, floating, in the theme's colours, a column browser with Select and Cancel). Tab goes to the two buttons, not into the columns.                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Screenshots              | `grim`, `slurp` and `wtype` are installed, `hyprshot` is not. `grim -g "x,y WxH"` takes one window, whose geometry `hyprctl clients -j` gives.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Shell                    | `quickshell -n -p /usr/share/omarchy/shell` is running (quickshell 0.3.2, qt6-base 6.12.1). The shell's source sits in `/usr/share/omarchy/shell`, so the plugin interface can be read there.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Toolkits                 | gtk4 4.24.2, libadwaita 1.10.0 (the same as the container), gtk4-layer-shell 1.3.0, libsecret 0.21.8.2, gnome-keyring 51.1 and libnotify 0.8.9 are installed.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Notifications            | `org.freedesktop.Notifications` is on the session bus, so libnotify and `notify-send` have a daemon. Its owner is the `quickshell` process, the shell's own daemon (checked 2026-12-23 with `busctl --user status`); it lists the capabilities `actions`, `body`, `body-markup`, `body-hyperlinks`, `persistence` and `icon-static`.                                                                                                                                                                                                                                                                                                                                                  |
| Tray                     | `org.kde.StatusNotifierWatcher` is there and a StatusNotifierHost is owned by the quickshell process: a tray icon (StatusNotifierItem) will show in the bar. Checked 2026-12-24 with Quickshell 0.3.2's own `SystemTray` as the host, on a private bus: an item the app registered with `RegisterStatusNotifierItem` appeared with its id, title, status, tooltip and `com.canonical.dbusmenu` menu, and `Activate`, `SecondaryActivate` and a menu click reached the app. Not checked: Omarchy's real bar drawing it, Waybar, Plasma, GNOME with the AppIndicator extension.                                                                                                         |
| Plasma and GNOME widgets | Not on this machine: no `plasmashell`, `kpackagetool6`, `gnome-shell`, `gjs` or `gnome-extensions`, and none of the `org.kde.plasma*` QML modules (2026-12-24). Only `node` and `qml6` exist, so the Plasma widget is loaded over stand-in modules and the GNOME extension is parsed, not run.                                                                                                                                                                                                                                                                                                                                                                                        |
| Secrets                  | `org.freedesktop.secrets`, `org.gnome.keyring` and `org.freedesktop.impl.portal.Secret` are on the bus: a Secret Service exists, so tokens go to libsecret. Whether it is unlocked at login was not checked.                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Theme                    | gsettings `color-scheme` is `prefer-dark`, `gtk-theme` `Adwaita-dark`, `icon-theme` `Adwaita`: a libadwaita window comes up dark with no work. A theme switch does change them: `omarchy-theme-set-gnome` sets them from the theme's mode (read in the script, section 1c, not run). `~/.config/omarchy/hooks/theme-set.d` holds the hooks; each gets the theme slug as `$1` (read in `omarchy-hook`).                                                                                                                                                                                                                                                                                |
| Plugins                  | `~/.config/omarchy/plugins` holds one plugin; `shell.json`, `themed` and `themes` exist next to it.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Launcher                 | `~/.local/share/applications` holds the web apps Omarchy installed, and `/usr/share/applications` has 82 entries. The launcher lists and starts an app installed there (verified by the author's install, section 5).                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Notice through GLib      | `GNotification` goes to `org.freedesktop.Notifications` when no `org.gtk.Notifications` service is there; none is on the author's bus or activatable. Measured on a private bus with a stand-in daemon, 2026-12-23: `Notify` carries `app_name` git-atlas, the hints `desktop-entry` and `image-path`, urgency 1 for GLib's High and Normal priorities and 0 for Low (Urgent would be 2); the default action is the key `default` and each button the key `app.notice('<parameter>')`; a notice with the same id sets `replaces_id`; once the daemon reports a notice closed GLib forgets it, and a later press of its button does nothing. Not measured against the Quickshell daemon itself. | measured with a stand-in |
| Autostart                | `~/.config/autostart/*.desktop` entries are started by `systemd-xdg-autostart-generator` as `app-<name>@autostart.service` (Bitwarden and Proton Mail Bridge run that way, 2026-12-23). The generator, run into a throwaway folder on a Git Atlas entry, gave `Type=exec`, `Restart=no`, `TimeoutStopSec=5s` and `Slice=app.slice`, and skips an entry that has `Hidden=true` or a `TryExec` that is not there.                                                                                                                                                                                                                                                                       |
| Packaging                | Flatpak 1.18.6 with its portal, and `yay`, are installed.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Toolchains               | `cargo` and `rustc` in `/usr/bin` (pacman), Python 3, Node through mise. No Swift, no Go. `tools/install-user.sh` can run there as it is if gcc and pkgconf are present (not checked).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |

## 1d. The plugin kit and D-Bus activation, read and run on 2026-12-24

| Item                 | Result                                                                                                                                                                                                                                                                                                                                                 |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Plugin folder        | `~/.config/omarchy/plugins/<username>.<name>/` with `manifest.json` (`schemaVersion` 1, `id`, `kinds: ["bar-widget"]`, `entryPoints.barWidget`, a `barWidget` block with `defaultSection`); `omarchy plugin validate <dir>` checks it (exit 0 for ours). Read in `/usr/share/omarchy/shell` and the kit's skill.                                       |
| Widget               | A `BarWidget` (`bar`, `barSize`, `underFullscreen`); the media widget's pattern is a glyph and a clipped title with a `NumberAnimation on x`, and `bar.showTooltip` and `hideTooltip` for the tooltip. Used as is.                                                                                                                                     |
| Card with a keyboard | The weather plugin's pattern: a `KeyboardPanel` whose content is a `PanelKeyCatcher` (signals for moves, Return, Esc, Tab, and every other key as `textKey`), with `blocked` set while a field has the focus. A `Ui/TextField` inside it takes typing. Used for the card and its commit box.                                                           |
| Offscreen            | `KeyboardPanel` is a layer shell window: offscreen Quickshell stops with "No PanelWindow backend loaded", and a widget that names it statically does not compile there. The widget loads its panel by file name for that reason, and a stand-in with the same properties is used to test the glue. The real panel's focus and placement were not seen. |
| Look command         | `omarchy agent look plugin` draws the widget in a floating window on the Hyprland screen when the display is on; its offscreen branch (`QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software quickshell -p <dir> --no-color`) was reproduced with a config of our own for the card, the keys and the panel.                                             |
| Scale                | `Style.space(600)` is 500 here: sizes written with it shrink by a sixth. The card is 500 wide.                                                                                                                                                                                                                                                         |
| Names                | A component named `Palette` is shadowed by QtQuick's own `Palette`; every property then reads undefined.                                                                                                                                                                                                                                               |
| `gapplication`       | `gapplication action APP NAME PARAM` parses PARAM as GVariant text: a string needs quotes and escapes, and JSON's escapes are GVariant's. A parameter of another type than the action's is refused by GLib and the app keeps running.                                                                                                                  |
| D-Bus activation     | With `DBusActivatable=true` and a service file (`Exec=git-atlas --background`), `gapplication action` on an app that is not running starts it through the bus. The app inherits the bus daemon's environment, not the caller's. Measured on a private bus; the service file is not on the author's live bus until `tools/install-user.sh` is run there.         |
| Bus                  | The author's session bus is `dbus-broker`, with a user services folder `~/.local/share/dbus-1/services` (it has fcitx5's).                                                                                                                                                                                                                                      |

Still open: whether the keyring is unlocked at login, the real `KeyboardPanel` under our card (placement, keyboard focus, width), and how a
widget for the other desktops (Plasma, GNOME Shell) would read the same feed. The plugin kit itself is read, and an Omarchy update can
rename what it uses. Those two widgets are written now (L4 step 4.5) and have not run on Plasma or GNOME.

## 1c. The theme, read in `/usr/share/omarchy` and `~/.local/state/omarchy` (2026-12-22)

Read from the scripts and the state folder, not by switching a theme (a switch would change the author's desktop).

- **Where.** `~/.local/state/omarchy/current/theme/colors.toml` is the palette of the current theme. Next to it: `theme.name` and
  `theme.generation`. The folder also holds the config files rendered for each app from `default/themed/*.tpl` (23 templates, none for GTK).
- **What a switch does, in order** (`omarchy-theme-set`): stage the theme in `current/next-theme` and render the templates there; `rm -rf
current/theme` and rename the staged folder into place; write `theme.generation` (`<pid>-<epoch>`, the script says it names the switch);
  write `theme.name`; hand the palette to the shell by IPC; run the retints of the visible apps in parallel; then, detached, the other
  retints, among them `omarchy-theme-set-gnome`, and last the `theme-set` hook. So `theme.generation` changing means the new `theme` folder is
  complete, and during a switch `current/theme` briefly does not exist.
- **Resolving the palette.** `omarchy-theme-color` turns `colors.toml` into the full set: legacy short names (`bg`, `fg`), ANSI names
  (`color0` to `color15`), derived shades (25 and 50 percent toward black, 20 percent toward white), `mode` (`mode`, `theme_type`, a
  `light.mode` file, else background luminance). Git Atlas ports that cascade and tests it against the tool on 29 files.
- **GTK and libadwaita.** `~/.config/gtk-4.0/gtk.css` exists and is empty. The only GTK CSS Omarchy ships is `default/gtk/glass.css`, a
  backdrop blur that `omarchy-theme-set-glass` imports into `gtk.css` while windows are "glassy". There is nothing to reuse for colours:
  libadwaita runs on its own light or dark sheet, and `omarchy-theme-set-gnome` only sets `color-scheme` (`prefer-light` or `prefer-dark`),
  `gtk-theme` (`Adwaita` or `Adwaita-dark`) and `icon-theme` from the mode. Measured in the app (2026-12-22, headless sway): a theme sheet that sets
  the CSS variables (`--accent-bg-color`) reaches rules that read `var(--accent-bg-color)`, but not rules that read the old `@accent_bg_color`
  name, which stayed libadwaita blue (`#3584e4`, where nord's accent is `#81a1c1`), and `@accent_color` came out black. The static CSS uses the variables.
  `var(--name, fallback)` works in GTK 4.24 (checked 2026-12-22 with no Omarchy theme: the renamed and copied file chips took the fallback
  `var(--blue-3)`). `emblem-ok-symbolic` is missing from this machine's Adwaita icons; `object-select-symbolic` exists.
- **Fonts.** `fc-match monospace` gives FiraCode Nerd Font, while gsettings `monospace-font-name` says Adwaita Mono. The `monospace` style class
  names the family `monospace`, which Pango resolves through fontconfig, so it should give the first (which font was drawn was not measured).

## 2. What of GitAtlasKit is portable

Read from the sources in `apps/macos/GitAtlasKit` (read only). About 6,000 lines in `Core`, 1,800 in `GitHub`, 760 in `Views`.

- **Portable as it is (about 91% of the lines):** `Core` and `GitHub` import only Foundation, apart from the files below. The git runner is
  `Process` with pipes, async through continuations: it exists in swift-corelibs-foundation, though behaviours (thread of the termination handler,
  `readabilityHandler`, SIGPIPE) must be run on Linux, not assumed. Regex literals and `NSRegularExpression` (18 uses) are available.
- **Stays on macOS:** `Views/` (SwiftUI, WidgetKit, ActivityKit, AppKit: graph lane drawing, widgets, colours). The lane geometry is plain math
  and could be moved to `Core`; the drawing is not portable.
- **Needs a Linux version:**
    - `GitHub/token-store.swift` uses the Keychain (`Security`): a protocol with a libsecret implementation (or an encrypted file if the check
      shows no Secret Service).
    - `Core/Watch/repo-watcher.swift` uses FSEvents (`CoreServices`): inotify on Linux, through the `notify` crate (PLAN.md decision 10; the GIO monitor does not recurse).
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
the extensions, and the two apps then drift. The author already writes Rust (the central data server).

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

**Option B, Rust with GTK4 and libadwaita**, chosen by the author on 2026-12-22 (option A had been recommended). Consequences: the git and GitHub logic is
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

**On the author's Omarchy machine (aarch64, Omarchy 4.6.1, Hyprland), the author's report:** the text bundle recreated the project and every checksum matched,
`tools/install-user.sh` built and installed it with cargo, the Omarchy launcher lists Git Atlas and starts it, and opening a repository shows
its branches, remotes and tags. It was not seen. So the launcher indexes `~/.local/share/applications`, and the aarch64 build works. (The
first transfer, a zip, arrived damaged: the checksums differed. A plain text script survived.)

**Not seen or not run:** the window on Hyprland (the author's report only), the icon in a task switcher, the Open button's folder dialog, Fedora.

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
