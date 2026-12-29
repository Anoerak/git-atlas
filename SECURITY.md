# Security policy

## Supported versions

Only the latest release of each app gets fixes: the VS Code extension, the macOS app and the Linux app. An edge build (the rolling
pre-release of an app) is a build of `main` and is fixed by the next push to it.

## Reporting a vulnerability

Please do not report a vulnerability in a public issue, a pull request or a discussion.

Use GitHub's private vulnerability reporting: the Security tab of the repository, then "Report a vulnerability"
(<https://github.com/Anoerak/git-atlas/security/advisories/new>). If that page is not open to you, contact the owner,
[@Anoerak](https://github.com/Anoerak), privately through GitHub.

Say which app and version it concerns, how to reproduce it and what it allows. Never include a real token or a private repository's content.
Say whether you want to be named when the fix is published.

## What counts

- A token that is logged, written to a file, shown or sent anywhere but to its own GitHub host.
- A command, a path or an address that is built from data of a repository, a pull request, a notification or the feed file, and that runs
  or opens something the person did not ask for.
- A way for another program or another user on the machine to make an app act on a repository it has not opened.

A report that needs an attacker who already controls your account or your machine is not one. A flaw in a dependency that Git Atlas
cannot reach is best reported to that project; the dependencies of each app are watched by Dependabot (`.github/dependabot.yml`).
