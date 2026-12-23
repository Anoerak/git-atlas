# Repository kit

Make targets for branches, commits, pull requests, releases and pre-commit checks, with GitHub Copilot CLI or
Claude Code writing the text. It works in any GitHub repository, github.com or Enterprise.

## Install in another repository

```bash
kit/install.sh ~/path/to/repository
```

Then edit `kit.config.sh` and `kit.local.sh` there, run `make github-setup`, and `make help`.
Running the installer again updates `kit/` only.

Needs bash, git, [gh](https://cli.github.com) signed in to the repository's host, and Node for the git guard.

## Accounts

- **GitHub**: `gh` uses the host of the repository's remote.
- **Commits**: with `KIT_GIT_EMAIL` set, `make commit` and `make pr` stop when git would use another address.
- **Copilot**: before anything is sent, the signed-in host is compared with the remote's host. `KIT_COPILOT_HOME`
  keeps a second sign-in apart from your default one. The comparison is by host, so two accounts on github.com are
  told apart only by that folder.
  Sign in once in that folder with `make copilot-setup`: a folder without a sign-in does not stop Copilot from
  finding a token elsewhere.
- **Claude**: a sign-in is not tied to a git host, so the account is shown and matched against `KIT_CLAUDE_ACCOUNT`,
  or confirmed, before anything is sent. `KIT_CLAUDE_CONFIG_DIR` keeps a second sign-in apart.

## `kit.config.sh`

| Setting | Meaning |
|---|---|
| `KIT_TAGLINE` | The line under the banner of `make help`, `doctor`, `stats` and `status` |
| `KIT_TOOLS` | `"Label::command::only on this OS::optional"`, one row each in `make doctor` |
| `KIT_MODULES` | Tags a title starts with, `[Name]`. Run `make github-setup` after changing them |
| `KIT_BRANCH_TYPES` | Branch types offered by `make branch` |
| `KIT_MILESTONE` | `off`, `optional` or `required` |
| `KIT_RELEASES` | One `"<tag prefix>|<changelog>"` per released product |
| `KIT_CHECKS` | `"Label::command::changed-path regex::optional"` |
| `KIT_DIFF_SKIP` | Git pathspecs never sent to the writer |
| `KIT_REVIEW_RULES`, `KIT_REVIEW_LIMIT` | What `make review-gate` lists |

Project targets (build, test) go in the repository's own `Makefile`, next to the `include`.

## Terminal polish

`kit/scripts/fancy.sh` draws the banner, the help, `make doctor`, `make stats` and `make status`, and runs build steps
behind a spinner that keeps the log until something fails:

```make
vscode-build: ## Build the VS Code extension
	@$(FX) step --cd apps/vscode "VS Code build" -- npm run build
```

A step over 8 seconds (`KIT_NOTIFY_AFTER`) sends a desktop notification. A failed step shows its last output and
keeps the full log in `.git/kit-last-failure.log`. `NO_COLOR=1` gives plain text, `KIT_ANIM=off` no animation and
`FX_VERBOSE=1` streams a step's output instead of the spinner. Other text printed by `$(FX)`: `say`, `ok`, `warn`,
`bad`, `skip "Label" "reason"` and `done "message"` (with the time since the banner).
