# Git Atlas

A Git client built around a commit graph, with pull requests and a notification inbox.
It exists on three surfaces. Each one is built on its own and has its own README.

| Folder | What it is | Version |
|---|---|---|
| `apps/vscode` | Extension for VS Code | 0.8.0 |
| `apps/macos` | macOS app (SwiftUI, Liquid Glass, notch and menu bar) | 0.1.0 beta 8 |
| `apps/linux` | Linux app (Rust, GTK4, libadwaita), Omarchy first, packages for Arch and Fedora | 0.1.0 |

The VS Code extension's TypeScript core is the reference. The macOS and Linux apps port its rules
and format strings.

[`FEATURES.md`](FEATURES.md) lists what each app does, with a box per app.

No workspace and no shared package. The root `Makefile` holds the git, GitHub and check targets from
[`kit/`](kit/README.md) and a shortcut per app: run `make help`.

## Build

From the root, `make build` builds what the machine can, and each app has its own targets (`make help`):

```bash
make vscode-package    # the .vsix, in apps/vscode
make vscode-install    # installs the newest .vsix in VS Code
make macos-install     # macOS only, TEAM=<team id>: Release build, zip in apps/macos/dist, installed
make linux-install     # builds and installs the launcher entry
make linux-packages    # the Arch package and the Fedora 45 RPM (also linux-pkg and linux-rpm; FEDORA=<release>)
```

Or by hand:

```bash
# VS Code
cd apps/vscode && npm ci && npm run build && npm test

# macOS: the Xcode project is generated, not stored
cd apps/macos && python3 tools/gen-xcodeproj.py   # then see apps/macos/README.md

# Linux (Arch, Omarchy): builds and installs the launcher entry
cd apps/linux && tools/install-user.sh
```

## Releases

One tag prefix per surface, since their pace differs: `vscode-v0.8.0`, `macos-v0.1.0-beta.8`,
`linux-v0.1.0`. Packages (`.vsix`, `.zip`, `.dmg`) are release assets, never committed.

## Layout notes

Each app keeps its own `design/` folder and notes for now. The icon is the same file in all three.

## Contributing, security and licence

[`CONTRIBUTING.md`](CONTRIBUTING.md) has the rules for a change and for reporting a bug, and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) how to
behave. A vulnerability is reported as [`SECURITY.md`](SECURITY.md) says. The licence is MIT, in [`LICENSE`](LICENSE).

**A request, not a term of the licence.** The author asks that this code, its history and its issues not be used to train, fine-tune or
evaluate AI models, and not be copied or scraped for that. The MIT licence allows any use and this request does not change it; it says
what the author would like.

<!-- gitatlas-canary-30d2fd27-617a-49d5-9582-760b052100f4 -->
