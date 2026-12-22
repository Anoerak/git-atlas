# __PROJECT__

- Read the existing code before changing a file, and verify what you assume against it.
- Never commit credentials or disable security checks.
- Never stage, commit, push, stash or switch branches, and never run `make branch`, `make commit`, `make pr` or `make release`: give the developer the commands. The hook (`.github/hooks/git-guard.json`) is a best-effort accident guard, not a security boundary. Do not overwrite unrelated work unless the developer asks for it.
- The developer's specific change request authorizes that change; otherwise ask before editing.
- Use focused checks while iterating and report what ran. Never claim a fix works without running it. `make precommit` runs the checks the changes affect.
- Run `make review-gate` on finished work. When it lists files, ask for an independent review before calling the work done.
