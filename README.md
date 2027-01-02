<div align="center">

<img src="apps/vscode/media/icon.png" alt="" width="88">

# Git Atlas

**The commit graph, your pull requests and your GitHub inbox, in one place.**

A Git client for VS Code, macOS and Linux. The macOS and Linux apps follow the rules of the extension, so a graph reads the same in each.

[![CI](https://github.com/Anoerak/git-atlas/actions/workflows/ci.yml/badge.svg)](https://github.com/Anoerak/git-atlas/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Security policy](https://img.shields.io/badge/security-policy-informational.svg)](SECURITY.md)

[What it does](#what-it-does) · [The apps](#the-apps) · [Screenshots](#screenshots) · [Demo](https://anoerak.github.io/git-atlas/) · [Install](#install) · [Tests and coverage](#tests-and-coverage) · [Development](#development) · [Contributing](#contributing-and-support)

<br>

<img src="docs/images/linux/tour.gif" alt="A tour of the Linux app: the graph, the changes, the pull requests and the inbox" width="860">

</div>

## What it does

| | |
| --- | --- |
| **A graph you can read** | Every local and remote branch with its tags and stashes, and your uncommitted changes on top. History loads in pages as you scroll. Search all of it, focus one branch, compare two refs. |
| **Changes and commits** | Stage, unstage, commit and amend with the diff beside the files. Stash, discard, and continue or abort a stopped rebase. |
| **History work from the graph** | Checkout, merge, rebase, cherry-pick, revert and reset, with undo and the reflog. Branch health compares every branch with the main branch. |
| **Pull requests** | The lists that need you, with checks, reviews, the conversation and the changed files. The Linux app also comments, reviews, merges and creates pull requests. |
| **A notification inbox** | GitHub notifications, marked done or muted without leaving the app. |
| **At a glance** | Live activities in the macOS notch and menu bar, in a bar widget on Omarchy, and in widgets for KDE Plasma and GNOME Shell. |

Each app has its own README. [FEATURES.md](FEATURES.md) lists every feature with a box per app, so the gaps between them are visible.

## The apps

| App | Built with | Version | Needs | Status |
| --- | --- | --- | --- | --- |
| [**VS Code extension**](apps/vscode/README.md) | TypeScript | 1.0.2 | VS Code 1.106 or newer, git 2.40 or newer for some tools | On the Visual Studio Marketplace and Open VSX, and as a `.vsix` with each release. Its core is the reference for the other apps. |
| [**macOS app**](apps/macos/README.md) | SwiftUI | 1.0.0 | macOS 27 | A signed and notarized download for Apple silicon, or built from source with your own developer team. |
| [**Linux app**](apps/linux/README.md) | Rust, GTK 4, libadwaita | 1.2.2 | GTK 4.14, libadwaita 1.8 | Written for Arch and Omarchy first, with packages for Arch, Fedora 45 and Bazzite. The Plasma widget has run on Bazzite. The GNOME one has not run on GNOME Shell yet. |
| [**Zed extension**](apps/zed/README.md) | Rust, WebAssembly | 0.0.1 | Zed | The base of the project. Nothing is built yet. |

What each app has checked and what it has not is written in its own README.

## Screenshots

All screenshots show made-up data.

### Linux

| Commit graph | Changes |
| --- | --- |
| ![The commit graph with the details of a commit](docs/images/linux/graph.png) | ![Staged, changed and untracked files](docs/images/linux/changes.png) |
| **Pull requests** | **Inbox** |
| ![Pull requests waiting for a review](docs/images/linux/pulls.png) | ![Unread GitHub notifications](docs/images/linux/inbox.png) |

The widget on the Omarchy bar opens a card with the same four views:

![The card of the Omarchy widget: graph, changes, pull requests and inbox](docs/images/omarchy/card.png)

### KDE Plasma

The widget on the panel of KDE Plasma, here on Bazzite, opens the same card:

| Graph | Changes |
| --- | --- |
| ![The Plasma widget on the graph, with a stopped rebase and a pull request whose checks are running](docs/images/plasma/graph.png) | ![The Plasma widget on the changes, with conflicted, staged, changed and untracked files](docs/images/plasma/changes.png) |
| **Pull requests** | **Inbox** |
| ![The Plasma widget on the pull requests, with the state of the checks of each](docs/images/plasma/pulls.png) | ![The Plasma widget on the inbox, with unread notifications](docs/images/plasma/inbox.png) |

You can try the card in your browser, with the same made-up data, on the [demo page](https://anoerak.github.io/git-atlas/). It is drawn by the code of the widgets, and nothing leaves the page.

### macOS

| Commit graph | Changes |
| --- | --- |
| ![The window of the macOS app on the commit graph, with the details of a commit](docs/images/macos/graph.png) | ![Staged, changed and untracked files in the macOS app](docs/images/macos/changes.png) |
| **Pull requests** | **Inbox** |
| ![A pull request with its conversation, checks and files in the macOS app](docs/images/macos/pulls.png) | ![The GitHub notifications in the macOS app](docs/images/macos/inbox.png) |

The notch opens a panel with the same four views:

![The notch panel of the macOS app on the pull requests](docs/images/macos/notch.png)

The widgets, drawn by the app from the same made-up data:

![Widgets for a branch, checks, pull requests, the inbox and the graph](docs/images/macos/widgets.png)

### VS Code

| Graph in an editor tab | A pull request |
| --- | --- |
| ![The commit graph in VS Code](apps/vscode/media/screenshots/graph-editor.png) | ![A pull request page in VS Code](apps/vscode/media/screenshots/pull-request-page.png) |

The extension has more views: [all of its screenshots](apps/vscode/media/screenshots).

## Install

```bash
git clone https://github.com/Anoerak/git-atlas.git
cd git-atlas
make doctor   # checks your machine
make help     # every target
```

### VS Code

Install Git Atlas for VS Code by anoerak from the [Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=anoerak.git-atlas-vscode), or from [Open VSX](https://open-vsx.org/extension/anoerak/git-atlas-vscode) if your editor uses that. Or download the `.vsix` of a `vscode-v*` release from [Releases](https://github.com/Anoerak/git-atlas/releases) and run `code --install-extension <file>.vsix`. The extension id is `anoerak.git-atlas-vscode`. A `.vsix` of 0.8.x (`local.git-atlas`) or of the 1.0.0 release (`anoerak.git-atlas`) has another id: uninstall it first, because both would register the same commands. To build it yourself (Node 26):

```bash
make vscode-package
make vscode-install
```

### macOS

Needs macOS 27 or later on a Mac with Apple silicon; the system Live Activity needs 27.3. Download `GitAtlas-<version>.zip` from [Releases](https://github.com/Anoerak/git-atlas/releases)
or the [Downloads page](https://anoerak.github.io/git-atlas/downloads.html), unzip it and move Git Atlas to Applications. It is signed
with a Developer ID and notarized by Apple.

To build it from source instead you need macOS 27.3, Xcode and the id of your Apple developer team. The project never stores one.

```bash
make macos-install TEAM=<team id>
```

### Linux

A package from [Releases](https://github.com/Anoerak/git-atlas/releases) (`linux-edge` holds the newest `main`); the [Downloads page](https://anoerak.github.io/git-atlas/downloads.html) lists the newest of each app with its checksums:

```bash
sudo pacman -U git-atlas-<version>-<arch>.pkg.tar.zst         # Arch and Omarchy, x86_64 or aarch64
sudo dnf install ./git-atlas-<version>.fc45.<arch>.rpm        # Fedora 45
rpm-ostree install ./git-atlas-<version>.fc45.<arch>.rpm      # Bazzite, then reboot
```

`<arch>` is `x86_64` or `aarch64` (Arch Linux ARM, Omarchy on a Mac). The releases up to `linux-v1.1.0` hold the Arch package for x86_64 only; for aarch64 take `linux-v1.2.0` or later. From `linux-v1.2.1` on, each package carries a build attestation that the release workflow of this repository made. Check it with the GitHub CLI, signed in (`gh auth login`, any free GitHub account), before you install the package as root; the last option is the commit of the release tag, so a package built from another commit fails too:

```bash
gh attestation verify git-atlas-<version>-<arch>.pkg.tar.zst \
  --repo Anoerak/git-atlas \
  --signer-workflow Anoerak/git-atlas/.github/workflows/release.yml \
  --source-digest "$(git ls-remote https://github.com/Anoerak/git-atlas.git refs/tags/linux-v<version> | cut -f1)"
```

Without a GitHub account, fetch the attestation from the public API and let `gh` check the file against it. This needs `curl` and `jq`, and no sign-in:

```bash
curl -s "https://api.github.com/repos/Anoerak/git-atlas/attestations/sha256:$(sha256sum git-atlas-<version>-<arch>.pkg.tar.zst | cut -d' ' -f1)" | jq -c '.attestations[].bundle' > attestation.jsonl
gh attestation verify git-atlas-<version>-<arch>.pkg.tar.zst --bundle attestation.jsonl \
  --repo Anoerak/git-atlas \
  --signer-workflow Anoerak/git-atlas/.github/workflows/release.yml \
  --source-digest "$(git ls-remote https://github.com/Anoerak/git-atlas.git refs/tags/linux-v<version> | cut -f1)"
```

An RPM is checked the same way, and for a package of `linux-edge` the tag is `linux-edge`. The packages of the releases up to `linux-v1.2.0` have no attestation: compare the file with the checksum the release page shows next to it (`sha256sum <file>`), which is the only check for them. The packages are not signed with a key; [SECURITY.md](SECURITY.md) says what the attestation covers and what it does not. To build from source and install for your user, without root:

```bash
make linux-install
```

This needs Rust, git, GTK 4.14, libadwaita 1.8, libsoup 3 and libsecret, and a Secret Service such as GNOME Keyring to keep your GitHub token. [apps/linux/README.md](apps/linux/README.md) has the package names for each distribution.

## Tests and coverage

Each app has its own tests, and one command runs them all:

| | Test | Coverage |
| --- | --- | --- |
| Everything this machine can run | `make test` | `make coverage` |
| VS Code extension | `make vscode-test` | `make vscode-coverage` |
| macOS app | `make macos-test` (on a Mac) | `make macos-coverage` (on a Mac) |
| Linux app | `make linux-test` | `make linux-coverage` (needs `llvm-cov` and `llvm-profdata`) |
| Zed extension | none yet | none |

The table is written by those commands from [docs/coverage.json](docs/coverage.json), between the two comments below. A row that the machine cannot measure keeps its last value, with its own date and commit. `make coverage-check` fails when the table does not match the file.

<!-- coverage:start -->
| App | Lines | Functions | Branches | Source files | Measured |
| --- | ---: | ---: | ---: | --- | --- |
| VS Code extension | 99.1% | 97.5% | 90.8% | 132 of 396 files, those the tests load | 30 Dec 2026, `3af339b`, Node v26.15.1 |
| macOS app | 79.4% | 76.9% | - | 148 files | 30 Dec 2026, `f73e931+`, swift-driver version: 1.168.6 Apple Swift version 6.4.4 |
| Linux app | 52.0% | 55.1% | - | 374 files | 30 Dec 2026, `3af339b`, rustc 1.100.1, LLVM 23.1.5 |
| Zed extension | no tests yet | | | | |

Share of lines by part:

- VS Code extension, by folder: `core` 99.0%, `host` 100.0%
- Linux app, by crate: `atlas-core` 95.6%, `atlas-github` 97.0%, `atlas-gtk` 26.7%
<!-- coverage:end -->

Lines, functions and branches are the share that a test ran. The VS Code extension is measured with the coverage built into Node, which sees only the files a test loads, so its row says how many of the source files that is. The Linux and macOS apps are measured with LLVM source-based coverage over every file of the product code that was built. Their `tests` folders are left out, but the unit tests of the Rust crates sit in the same files as the code and are counted with it. The Rust report holds no branch data here, so that cell is empty.

The macOS row is for the Kit only (`apps/macos/GitAtlasKit`). The app and its widgets in `apps/macos/App` have no tests and are not measured.

## Development

```bash
make help        # every target
make build       # builds what this machine can
make precommit   # runs the checks your changes affect
```

| Path | Contents |
| --- | --- |
| `apps/vscode` | The VS Code extension. Its TypeScript core is the reference for the other apps |
| `apps/macos` | The macOS app and its Swift package |
| `apps/linux` | The Rust crates, the desktop widgets, the packaging and the data files |
| `apps/zed` | The base of the Zed extension |
| `docs` | The images of this README and the coverage totals |
| `kit` | [Shared `make` targets](kit/README.md) for Git, GitHub and the checks |
| `tools/coverage` | The scripts that measure coverage and keep the table above |
| `.github` | CI, release and labelling workflows, issue forms and the labels |

## Releases

Each app is released on its own: `vscode-v1.0.2`, `macos-v1.0.0`, `linux-v1.2.2`. The channels (stable, rc, beta and the moving edge build) are described in [CONTRIBUTING.md](CONTRIBUTING.md#releases). The changes to the extension are in its [changelog](apps/vscode/CHANGELOG.md).

## Privacy and security

Git Atlas runs your local `git` and talks to the GitHub host you sign in to. Your token is kept in the secure storage of the system: the Keychain on macOS, the Secret Service on Linux, and VS Code's own sign-in in the extension. Author pictures come from Gravatar, which receives a hash of the author's email address; for a GitHub noreply address, the macOS and Linux apps ask GitHub for the picture of the account number in it instead. A setting turns the pictures off. The Linux and macOS apps can also ask GitHub for the newest release, off until you choose it, and download it; they never install it. The macOS app asks without your token.

A vulnerability is reported privately, as [SECURITY.md](SECURITY.md) describes.

## Contributing and support

- Report a bug or ask for a feature in [Issues](https://github.com/Anoerak/git-atlas/issues/new/choose). The Linux app has Report a Bug in its main menu.
- Ask a question in [Discussions](https://github.com/Anoerak/git-atlas/discussions).
- Read [CONTRIBUTING.md](CONTRIBUTING.md) before you open a pull request, and the [code of conduct](CODE_OF_CONDUCT.md).

## License

Git Atlas is released under the [MIT license](LICENSE).

**A request, not a term of the licence.** The author asks that this code, its history and its issues not be used to train, fine-tune or
evaluate AI models, and not be copied or scraped for that. The MIT licence allows any use and this request does not change it; it says
what the author would like.

<!-- gitatlas-canary-30d2fd27-617a-49d5-9582-760b052100f4 -->
