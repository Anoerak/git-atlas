# Security policy

Git Atlas handles GitHub tokens and reads repositories and pull requests that other people wrote, so a vulnerability can matter. This
policy says how to report one, what to expect afterwards, and what it covers.

## Supported versions

| App | Supported | Fixes are published as |
|---|---|---|
| VS Code extension | The latest release | A release tagged `vscode-v*`, with its `.vsix` |
| macOS app | The latest release | A release tagged `macos-v*` |
| Linux app | The latest release | A release tagged `linux-v*`, with the RPM and the Arch package |
| Zed extension | Not released yet | |

Until an app has a stable release, its latest pre-release (beta or rc) is the supported one. An edge build is a build of `main` and is fixed by
the next push to it. Older versions get no fixes: update to the latest release.

## Reporting a vulnerability

Do not report a vulnerability in a public issue, a pull request or a discussion.

Report it privately through GitHub: the Security tab of the repository, then "Report a vulnerability"
(<https://github.com/Anoerak/git-atlas/security/advisories/new>). Only you and the maintainer can see the report, and a fix can be prepared
in a private fork before anything is public. If that page is not open to you, contact the owner, [@Anoerak](https://github.com/Anoerak),
privately through GitHub.

A report is easiest to act on when it says:

- which app and version it concerns (`git-atlas --version` for the Linux app) and on which system;
- what the flaw is and what it allows an attacker to do;
- how to reproduce it, or a proof of concept;
- whether you intend to publish, and when;
- how you want to be credited: by name, by handle, or not at all.

Never include a real token or the content of a private repository. If a token appears in a report, revoke it.

## What to expect

Git Atlas is maintained by one person, so these are targets and not guarantees. You are told at each step.

| Step | Target |
|---|---|
| Acknowledgement of the report | Within 5 business days |
| Assessment: confirmed, not a vulnerability, or more information needed | Within 14 days |
| Fix or mitigation of a confirmed vulnerability | Within 90 days, sooner for a high severity |
| Advisory | Published together with the fix |

A confirmed vulnerability is published as a GitHub Security Advisory that names the affected and the fixed versions, and a CVE is requested
through GitHub for any rated moderate or higher. The reporter is credited in the advisory unless they ask not to be.

## Coordinated disclosure

Keep the details private until the fix is released, or until 90 days after the report, whichever comes first. A different date can be agreed
in the report thread when a fix needs more time, or earlier when the flaw is already being exploited.

## Scope

In scope, for any of the apps:

- **Credentials.** A GitHub token that is logged, written to a file, shown, or sent anywhere but to the GitHub host it was entered for.
- **Injection.** A command, an argument, a path or an address built from the data of a repository, a pull request, a notification or the
  feed file, that runs or opens something the person did not ask for. This includes a repository whose own Git configuration makes an app
  run code.
- **Untrusted content.** Script execution, or the loading of remote content, from a pull request description, a comment or a diff.
- **Local abuse.** A way for another program, or another user on the machine, to make an app act on a repository it has not opened or to
  read what it holds.
- **Updates and packages.** A way to make an update check, a package or a release install or run something other than what was published.
- **The repository's automation.** A flaw in a workflow or the release pipeline that lets a pull request from outside run with secrets,
  or publish a release.

Out of scope:

- A report that needs an attacker who already controls your GitHub account, your machine, your session or root.
- Findings of an automated scanner with no demonstrated impact.
- A repository so large or malformed that an app is slow or uses a lot of memory. Report that as a bug, unless it lets the content escape
  the app.
- A flaw in a dependency that Git Atlas cannot reach. Report it to that project; Dependabot watches the dependencies of each app.
- Social engineering, physical access and spam.
- A version that is no longer supported.

## Safe harbour

Research done in good faith and within this policy is welcome. The maintainer will not take legal action over it and will work with you on
the fix. In return:

- test against your own accounts, repositories and machines only;
- do not access, change or keep data that is not yours, and stop and report as soon as you reach some;
- do not degrade GitHub or anyone else's service;
- keep the details private as described under coordinated disclosure.

GitHub's own terms still apply to what you do on GitHub.

## How the project protects itself

- **Tokens.** The macOS app keeps its token in the Keychain and the Linux app in the Secret Service of the session; neither writes it to a
  file. The VS Code extension uses the GitHub sign-in of VS Code itself.
- **Untrusted input.** The VS Code extension rebuilds the HTML of descriptions and comments from an allow-list of tags and attributes, is
  read-only toward GitHub, and stays off in an untrusted workspace.
- **Updates and packages.** The Linux update check downloads a package and verifies its checksum, and never installs it; it does not check the
  build attestation. The packages carry no signing key of ours. From Linux 1.2.1 on the release workflow attests them (build provenance,
  checked with `gh attestation verify`, see the README, which also has a way without a GitHub account): that shows a file came out of that workflow's run for a given commit, and that a
  file put on the release page later does not verify. It does not show that the build itself was free of a fault in a dependency or in
  the workflow. The releases up to 1.2.0 have the checksum of the release page only.
- **The repository.** Private vulnerability reporting, secret scanning with push protection, Dependabot alerts and security updates, and
  CodeQL code scanning are on. `main` takes pull requests only, with passing checks, and the actions of the workflows are pinned to full
  commit SHAs.
