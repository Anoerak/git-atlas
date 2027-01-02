# Contributing

Be kind: the [code of conduct](CODE_OF_CONDUCT.md) applies. A vulnerability is not reported here but as [SECURITY.md](SECURITY.md) says.

## Report a bug or suggest a feature

Open an issue with the Bug or Feature template. Say which app and which version: for the Linux app `git-atlas --version` (and your
distribution and desktop; the Linux app's main menu has Report a Bug…, which fills them in and opens or creates the issue), for the extension the version in VS Code's Extensions view, for the macOS app the version in its menu. Remove
tokens and private names first.

## Set up

`make help` lists every target, `make doctor` checks your machine. Each app has its own README under `apps/`.

## A change

1. `make branch` creates `user/type/module/...`. The type in the name sets the pull request's label.
2. Make the change, then `make precommit`.
3. `make commit`, then `make pr`.

Linux text a person sees goes through the catalogs, see "Translations" in [`apps/linux/README.md`](apps/linux/README.md); the translations are
machine made and a fix by a native speaker is welcome.

A pull request needs a title starting with `[VSCode]`, `[macOS]`, `[Linux]`, `[Zed]` or `[Internal]`, and a milestone.
Update `apps/vscode/CHANGELOG.md` when an extension user can notice the change.
Update [`FEATURES.md`](FEATURES.md) when a feature is added, removed or changed in any app.

By sending a change you agree that it is under the same licence as the rest, the MIT licence in [`LICENSE`](LICENSE).

## Labels and milestones

- The labels are declared in [`.github/labels.tsv`](.github/labels.tsv). `make github-labels` creates or updates them on the repository, and CI fails when a workflow or template applies one the file does not declare.
- The app labels (`vscode`, `macos`, `linux`, `zed`) come from the files a pull request touches, the type labels (`enhancement`, `bug`, `refactor`, `tests`, `documentation`) from the type in the branch name.
- A new issue gets `needs-triage` until someone has looked at it. `needs-info` means the reporter has to answer, `blocked` that it waits on something else.
- A milestone is the next release of one app, like `Linux 0.1.0` or `VS Code 0.9.0`. Every pull request has one, except dependency updates; put it on the issue too once you know it.

## Releases

Every push to `main` updates a draft release per app from the merged pull requests (`skip-changelog` leaves one out).
Raising a version or changing the channel publishes it and creates the tag:

| App | Version is in |
|---|---|
| VS Code | `apps/vscode/package.json` |
| macOS | `MARKETING_VERSION` and `CURRENT_PROJECT_VERSION` in `apps/macos/tools/gen-xcodeproj.py` |
| Linux | `apps/linux/Cargo.toml` |

### Channels

| Channel | How to release on it | Tag |
|---|---|---|
| stable | `stable` in `apps/<app>/release-channel` | `linux-v1.2.1` |
| rc | `rc` in that file | `linux-v1.2.1-rc.1` |
| beta | `beta` in that file | `linux-v1.2.1-beta.1` |
| edge | nothing to do: every push to `main` that touches the extension or the Linux app | `linux-edge` (moves) |

A release of the extension carries its `.vsix`; one of the Linux app carries an RPM for Fedora 45 and an Arch package.

Run the Release workflow by hand to cut the next rc or beta of the same version. On macOS the number is
`CURRENT_PROJECT_VERSION`, so raise that instead.

## Protecting `main`

The rules are in `.github/rulesets/main.json`: pull requests only, passing checks, no force push or deletion.
Only repository admins can bypass them. GitHub enforces them on a public repository or a paid plan. Apply once:

```sh
gh api -X POST repos/Anoerak/git-atlas/rulesets --input .github/rulesets/main.json
```
