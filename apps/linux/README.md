# Git Atlas for Linux

The Linux version of Git Atlas and PR Overview, next to the macOS app in `../git-atlas-macos`. Arch first, and it has to work perfectly on
Omarchy, started from the launcher like any app. Fedora second. [PLAN.md](PLAN.md) has the decisions and the milestones,
[design/research/LINUX.md](design/research/LINUX.md) what Omarchy ships and what is still unverified.

**Status: a thin proof, not the app.** A window that lists the branches, remotes and tags of one repository, with a launcher entry and an icon.

## Layout

- `crates/atlas-core`: git logic, no UI and no dependencies. A port of GitAtlasKit's refs reader. Builds and tests on any system with git.
- `crates/atlas-gtk`: the `git-atlas` binary, GTK4 and libadwaita (libadwaita follows the system light or dark setting).
- `data/`: the `.desktop` launcher entry and the icon, both named by the app id `dev.gitatlas.GitAtlas`.
- `tools/install-user.sh`: builds and installs for the current user (`~/.local/bin`, `~/.local/share/applications`, no root).
- `design/research/`: research notes and `omarchy-check.sh`, a read only script to run on the Omarchy machine.

## Build and run

Needs Rust, git, and the GTK4 and libadwaita development packages (Arch: `pacman -S rust gtk4 libadwaita`; Fedora: `dnf install rust cargo gtk4-devel libadwaita-devel`).

```bash
cargo test -p atlas-core          # the git logic, runs anywhere
cargo run -p atlas-gtk -- /path/to/repo
tools/install-user.sh             # installs with a launcher entry
```

Started without an argument, it opens the current folder when that is a repository, else it asks for one.
