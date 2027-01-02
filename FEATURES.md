# Features

What each app does, one row per feature. It is the list to read before building something and the list to update after.

**Keep it current.** When a change adds, removes or changes a feature in any app, edit its row in the same pull request: tick the box
for the app that now has it, or add a row. A feature that exists in another app but not yours stays unticked: that is the gap list.
The pull request template asks for it.

How to read it: ☑ the app has it, ☐ it does not (yet), n/a it does not make sense there (for example a notch in an editor).
A row says a feature exists, not that it was run on every machine: each app's own README and PLAN.md say what is verified and what is not.

Read on 2026-12-29 from the code and READMEs: VS Code 0.8.0 and Linux 0.1.0 at branch
`anørak/feature/linux/graph-changes-and-settings`; the macOS column has since been kept up to version 1.0.0. The macOS and VS Code columns come from their READMEs and a read of their sources,
without running them.

## Graph and history

| Feature | VS Code | macOS | Linux | Note |
| --- | :---: | :---: | :---: | --- |
| Commit graph with lanes and badges for branches, remotes, tags, stashes | ☑ | ☑ | ☑ | |
| History loaded in pages as you scroll | ☑ | ☑ | ☑ | |
| Show or hide remotes, tags and stashes; filter to chosen branches | ☑ | ☑ | ☑ | |
| Search the whole history | ☑ | ☑ | ☑ | |
| First parent only, collapse plain commits, date headings | ☑ | ☑ | ☑ | |
| Focus a branch (the rest fades) | ☑ | ☑ | ☑ | |
| Select a commit for Compare | ☑ | ☑ | ☑ | |
| Hover card on a commit | ☑ | ☑ | ☑ | |
| Pinned commits with a note | ☑ | ☑ | ☑ | |
| Hide one branch from the graph (the eye) | ☑ | ☑ | ☑ | Linux: the eye on a branch row; the eye on the Branches heading leaves out the merged ones |
| Drag a branch label onto a commit to move it | ☑ | n/a | n/a | Dropped on macOS and Linux for good; the extension keeps it. "Move Branch Here" in the menu of a commit does the same everywhere |
| Gravatar pictures with initials as the fallback | ☑ | ☑ | ☑ | macOS and Linux also show GitHub's picture for a commit made with a numbered GitHub noreply address |
| Branch, remote and tag names as folders in the left panel, cut at their slashes | ☐ | ☑ | ☑ | A setting turns it back into one list |
| Choose how many commits a page of history reads | ☑ | ☑ | ☑ | macOS reads 500 unless Settings says otherwise |

## Working changes

| Feature | VS Code | macOS | Linux | Note |
| --- | :---: | :---: | :---: | --- |
| Staged, unstaged and untracked lists; stage and unstage | ☑ | ☑ | ☑ | |
| Discard changes of a file or a section | ☑ | ☑ | ☑ | macOS: per file, per folder and all tracked changes, from buttons and the right-click menu |
| Commit box with amend | ☑ | ☑ | ☑ | |
| Create a stash from the Changes page | ☑ | ☐ | ☐ | macOS has it in its Kit, no button |
| Stash list: apply, pop, drop | ☑ | ☑ | ☑ | |
| Changed files as a list or a tree | ☑ | ☑ | ☑ | |
| Diff of a file | ☑ | ☑ | ☑ | VS Code uses its own diff editor; macOS and Linux draw inline or side by side |
| Continue, skip or abort a stopped rebase, with its progress | ☑ | ☑ | ☑ | |
| Warn about secrets and sensitive files before they are committed, and in the history on request | ☐ | ☑ | ☐ | By file name and well known key formats, all on the machine; the value is never shown or kept. Linux and VS Code to follow |

## Branches, tags and history editing

| Feature | VS Code | macOS | Linux | Note |
| --- | :---: | :---: | :---: | --- |
| Checkout; create a branch or a tag at a commit | ☑ | ☑ | ☑ | |
| Rename a branch | ☑ | ☑ | ☑ | |
| Delete a branch or a tag | ☑ | ☑ | ☑ | |
| Delete a remote branch; push a tag | ☑ | ☑ | ☑ | |
| Merge a branch | ☑ | ☑ | ☑ | |
| Preview of the merge before it runs (conflicts, files, overlap) | ☑ | ☑ | ☑ | |
| Rebase onto a commit or a branch | ☑ | ☑ | ☑ | |
| Interactive rebase editor | ☑ | ☑ | ☑ | |
| Cherry-pick; revert; reset (soft, mixed, hard) | ☑ | ☑ | ☑ | |
| Cherry-pick onto another branch, built on a copy | ☑ | ☑ | ☑ | |
| Move a branch here, with a dialog | ☑ | ☑ | ☑ | |
| Where did this go? | ☑ | ☑ | ☑ | |
| Release notes since a ref | ☑ | ☑ | ☑ | |
| Compare two refs (tips, since merge base, working tree) with a conflict banner | ☑ | ☑ | ☑ | |
| Undo the last action; Reflog | ☑ | ☑ | ☑ | |
| Branch health | ☑ | ☑ | ☑ | |
| Lost and Found: commits no ref reaches any more, kept as a branch | ☐ | ☑ | ☑ | The reflogs are read first; a deeper search reads every object to find what they forgot |
| Hide the branches merged into the main branch in the left panel | ☐ | ☑ | ☑ | macOS and Linux: an eye on the Branches heading, remembered; their "merged" label is measured against the main branch, VS Code's against the branch checked out |
| Fetch, Pull, Push | ☑ | ☑ | ☑ | |
| Force push with lease after a rewrite, as a setting | ☑ | ☑ | ☑ | |
| Several repositories in one window | ☑ | ☑ | ☑ | |
| Add a folder of repositories at once | ☐ | ☑ | ☑ | |
| Remove a file from the whole history, with a dry run first | ☐ | ☐ | ☐ | Planned for macOS first (issue 73) |
| Blame, file history | ☐ | ☐ | ☐ | Not planned in any app yet |
| Remove a file from every commit of every branch and tag, with a preview, a backup and a guarded force push | ☐ | ☑ | ☐ | Refused while stashes, other worktrees or changes would keep the old commits. Linux and VS Code to follow |

## Pull requests and inbox

| Feature | VS Code | macOS | Linux | Note |
| --- | :---: | :---: | :---: | --- |
| Lists: mine, review requested, waiting, drafts, old | ☑ | ☑ | ☑ | |
| Details: reviewers, checks, changed files and their diff | ☑ | ☑ | ☑ | |
| Conversation page: description, comments, reviews, threads | ☑ | ☑ | ☑ | Read only in VS Code and macOS |
| A branch in the graph carries its pull request and checks | ☑ | ☐ | ☐ | |
| Comment or reply | ☐ | ☑ | ☑ | macOS: under the conversation, and Reply under a thread |
| Submit a review (approve, request changes) | ☐ | ☑ | ☑ | |
| Merge a pull request, or turn on auto-merge | ☐ | ☑ | ☑ | macOS: a sheet that names the branches and the commit |
| Edit title, description, labels, reviewers, draft and open state | ☐ | ☑ | ☑ | |
| Assignees, milestone, reactions, edit a comment, Projects | ☐ | ☑ | ☑ | |
| Create a pull request | ☐ | ☑ | ☑ | macOS: from a branch already pushed; not to another repository from a fork |
| Right-click: open on GitHub, copy link, show in graph | ☑ | ☑ | ☑ | |
| Choose the repositories and organizations the lists cover | ☑ | ☐ | ☐ | The macOS and Linux searches are not narrowed: they list all of your pull requests |
| GitHub Enterprise host | ☑ | ☑ | ☑ | |
| Sign in with a token kept in the system keychain | ☐ | ☑ | ☑ | |
| Sign in with the editor's GitHub account | ☑ | n/a | n/a | |
| Sign in in the browser (device flow) | n/a | ☑ | ☑ | |
| Inbox: read, done, mute | ☑ | ☑ | ☑ | |
| Open the inbox on the web from the inbox page | ☐ | ☑ | ☑ | macOS: a button above the list; Linux: a button under the list. Both are for the messages the API does not carry, and a security alert thread opens the repository's alerts page |
| Choose what the inbox gathers, shows and counts | ☐ | ☑ | ☑ | Linux: Settings, Inbox: what is asked of GitHub (everything not done, only unread, only where you take part), a switch for each reason a thread can have, repositories and organizations to leave out, and a narrow count (review requests, mentions, assignments only). A thread left out is not in the list, the badge, the notch or the tray, and stays one click away under "Show hidden"; macOS: Settings, Inbox, with the same choices |
| Alerts for a review request, failing checks, requested changes | ☑ | ☑ | ☑ | |
| System notifications | ☐ | ☑ | ☑ | VS Code uses its own messages |
| Quiet time | ☐ | ☑ | ☑ | macOS: from Settings, the notch's gear menu or the Control Center control |

## Beyond the window

| Feature | VS Code | macOS | Linux | Note |
| --- | :---: | :---: | :---: | --- |
| Count of what needs you in a status area | ☑ | ☑ | ☑ | Status bar, menu bar item, tray icon |
| Notch panel with tabs | n/a | ☑ | ☑ | Linux: a widget in the Omarchy bar, not a hardware notch |
| Live activities (rebase, push, checks, merge, review request) | n/a | ☑ | ☑ | |
| The current activity in words at rest, without opening anything | n/a | ☑ | ☑ | A line that scrolls when it does not fit: in the bar on Linux, under the notch on macOS, where Settings can switch it off |
| Desktop widgets | n/a | ☑ | ☑ | Linux: a Plasma widget, which has run on Plasma 6 on Bazzite, and a GNOME extension, which has not run on GNOME Shell |
| gitatlas:// links | ☐ | ☑ | ☑ | |
| Open at login; keep running in the background | n/a | ☑ | ☑ | |
| Welcome guide | ☑ | ☑ | ☑ | |
| Settings window | ☑ | ☑ | ☑ | |
| Preview of the notch and its activities in Settings | n/a | ☑ | ☑ | Follows the switches, with made-up activities. Linux draws the bar widget with its tray icon and banner; macOS the notch and the Live Activity |
| Shortcuts list | ☐ | ☑ | ☑ | VS Code lists its keys in the README only |
| Keys for the panels, the next repository and the inbox | n/a | ☑ | ☑ | macOS lists them in Settings, Shortcuts |
| More than one window, each with its own repositories | n/a | ☑ | ☑ | The open windows come back at the next start. New window: Command N on macOS, Ctrl+N on Linux |
| Translations | ☐ | ☑ | ☑ | Linux and macOS: 15 languages, the window, the notices and the widgets, machine translated. What goes to others (a bug report, the request to the assistant, release notes) stays English |
| Choose the language of the window in Settings | ☐ | ☑ | ☑ | Linux and macOS: the system's, English or one of the 15; a restart applies it. The widgets follow the desktop or the system |
| Check for a newer package of the app, fetch it and check it against GitHub's checksum | ☐ | ☑ | ☑ | From the releases of the repository, off until chosen, once a day; neither app installs. Linux shows the install command; macOS keeps the download in Downloads |
| About window with the version, build and system facts, to copy or save | n/a | ☑ | ☑ | Linux: main menu, About Git Atlas; the build facts are the commit (when the package was built from a checkout), the Rust version, the profile and the target, and the system facts are those of a bug report; macOS: the app menu, About Git Atlas; the build facts are the commit (when built from a checkout), the Xcode version, the configuration and the target; VS Code has its Extensions page |
| Report a bug from the app: read the text first, then open it on GitHub or create the issue with your account | ☐ | ☑ | ☑ | macOS: the Help menu; Linux: main menu, Report a Bug…; the text holds the version, build, distribution, desktop and toolkit and nothing of your repositories or token; creating needs a github.com sign-in that may write issues |
| Selectable looks and icon variants | n/a | ☑ | ☑ | Both: Catppuccin Mocha and Latte, Nord, Dracula and Gruvbox. Linux also has desktop looks and looks of your own; on macOS the icon changes in the Dock and app switcher while the app runs |
| Commit message writer | ☑ | ☑ | ☑ | VS Code uses Copilot; macOS and Linux run the assistant you pick |
| Choose who writes the commit message: Claude, OpenAI, Gemini, Copilot or your own command | ☐ | ☑ | ☑ | VS Code uses Copilot |
| Pull request title, description and label suggestions | ☐ | ☑ | ☑ | |
| Installable package | ☑ | ☑ | ☑ | VS Code: a `.vsix`, the Visual Studio Marketplace and Open VSX; a zip signed for one Mac; Linux: an Arch package and an RPM for Fedora and Bazzite, built here in containers (aarch64), built locally and installed on an x86_64 Bazzite 45 machine where it runs (reported by the author on 2027-01-01; a file from a release has not been reported installed), built by CI on each merge to main and attached to linux-edge (run on GitHub: the Arch package and the RPM for x86_64 and for aarch64, the Arch package for aarch64 since 2027-01-01, built in the root file system of Arch Linux ARM after a check of its signature; it also ran here in podman; no aarch64 file from GitHub was opened or installed), an AUR recipe that builds the release tag (not published), no Flatpak; the Linux packages of a release from 1.2.1 on carry a build attestation made by the Release workflow (ran on GitHub on the edge build of 2027-01-02 and was checked with gh attestation verify on one package) |
| Several accounts or hosts (GitLab, Codeberg and others) | ☐ | ☐ | ☐ | |
