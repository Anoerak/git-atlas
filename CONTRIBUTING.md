# Contributing

## Set up

`make help` lists every target, `make doctor` checks your machine. Each app has its own README under `apps/`.

## A change

1. `make branch` creates `user/type/module/...`. The type in the name sets the pull request's label.
2. Make the change, then `make precommit`.
3. `make commit`, then `make pr`.

A pull request needs a title starting with `[VSCode]`, `[macOS]`, `[Linux]` or `[Internal]`, and a milestone.
Update `apps/vscode/CHANGELOG.md` when an extension user can notice the change.
Update [`FEATURES.md`](FEATURES.md) when a feature is added, removed or changed in any app.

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
| stable | `stable` in `apps/<app>/release-channel` | `linux-v1.2.0` |
| rc | `rc` in that file | `linux-v1.2.0-rc.1` |
| beta | `beta` in that file | `linux-v1.2.0-beta.1` |
| edge | nothing to do: every push to `main` that touches the app | `linux-edge` (moves) |

A release of the extension carries its `.vsix`; one of the Linux app carries an RPM for Fedora 45 and an Arch package.

Run the Release workflow by hand to cut the next rc or beta of the same version. On macOS the number is
`CURRENT_PROJECT_VERSION`, so raise that instead.

## Protecting `main`

The rules are in `.github/rulesets/main.json`: pull requests only, passing checks, no force push or deletion.
Only repository admins can bypass them. GitHub enforces them on a public repository or a paid plan. Apply once:

```sh
gh api -X POST repos/Anoerak/git-atlas/rulesets --input .github/rulesets/main.json
```
