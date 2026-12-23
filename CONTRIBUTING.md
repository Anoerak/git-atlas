# Contributing

## Set up

`make help` lists every target, `make doctor` checks your machine. Each app has its own README under `apps/`.

## A change

1. `make branch` creates `user/type/module/...`. The type in the name sets the pull request's label.
2. Make the change, then `make precommit`.
3. `make commit`, then `make pr`.

A pull request needs a title starting with `[VSCode]`, `[macOS]`, `[Linux]` or `[Internal]`, and a milestone.
Update `apps/vscode/CHANGELOG.md` when an extension user can notice the change.

## Releases

Every push to `main` updates a draft release per app from the merged pull requests (`skip-changelog` leaves one out).
Raising a version publishes it and creates the tag:

| App | Version is in |
|---|---|
| VS Code | `apps/vscode/package.json` |
| macOS | `MARKETING_VERSION` and `CURRENT_PROJECT_VERSION` in `apps/macos/tools/gen-xcodeproj.py` |
| Linux | `apps/linux/Cargo.toml` |
