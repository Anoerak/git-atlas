# Git Atlas for macOS, 0.1.0 beta 10

A first build to use and test. It is signed for this Mac only, with a personal development certificate.

## Install

Quit any running Git Atlas (also the one from Xcode, they share settings), then:

```bash
DEVELOPMENT_TEAM=<team id> tools/build-install.sh
```

That builds Release, writes `dist/GitAtlas-0.1.0-beta.<build>.zip` and installs `~/Applications/GitAtlas.app`. If Git Atlas is running
from there it is not replaced, and the script prints the command to run after you quit it. The system shows Live Activities only for
an app installed in `~/Applications`. Open it from there.

## First run

1. Sidebar, Open Repository…, pick a repository.
2. Pull requests or Inbox: type a token (classic, scopes `repo` and `read:org`) and the host (`github.com` or `<tenant>.ghe.com`).
   The token is kept in your Keychain. Create one from the "Create a token" button on the form.
3. Allow notifications when macOS asks, if you want them.

## Changed in beta 10

- Dragging a branch label over a commit now says what the drop would do, on that row, in the extension's words: "Fast-forward, adds 2
  commits", "Moves the branch back, 2 commits leave main", "Not a fast-forward", or "Move <branch> here" when the commit is outside the loaded
  rows. Nothing shows on the branch's own commit. The judgement is the extension's own `relate`, compared on every pair of commits of a
  repository with a merge. The drop still opens the same dialog.

## Changed in beta 9

- Focus a branch. Right-click a branch label (in the graph or in the side panel), "Focus on This Branch": its own commits stay at full strength
  and the rest of the graph fades, lanes included. A line under the list says how many commits are lit ("Focused on side · 2 of 6 commits at full
  strength"), with a "Clear focus" button; Esc clears it too. It is off by default and never follows the pointer. The commits that light up are the
  ones the extension lights up, compared on six cases of a repository with a merge and uncommitted changes.
- Select for compare. Right-click a commit, "Select for Compare" (or ⌥ click a row); the row is tinted and a line under the list says so. On
  another commit the menu then offers "Compare with <hash>" (the same merge-base view as "Compare with HEAD"). "Clear Compare Selection" or the
  button in the line cancels.
- P pins or unpins the selected commit in the graph. The Shortcuts pane lists it with the other new ones.
- Settings is laid out as the Settings board draws it: the panes in a list on the left. Notch has the Live Activities group: where activities
  show, and one switch for each of the five kinds (stopped rebase, merge or cherry-pick; push; checks; merged; review requested), plus the short
  explanations the board has. Accounts has the Refresh group: how often pull requests (default 5 minutes) and notifications (default 1 minute,
  never faster than GitHub asks) are read. Repositories has "Add a Folder of Repositories…", which adds every repository up to three levels down.
- Git Atlas now lives in one repository with the extension and the Linux app (`apps/macos`). Nothing changes for the app itself.

## Changed in beta 8

- Move branch here. Right-click a commit, "Move Branch Here", pick a local branch, or drag a branch label in the graph onto a commit. A sheet says
  whether it is a fast-forward or moves the branch back, what happens to your files (the checked-out branch can only go forward, otherwise use
  Reset), what the upstream does, and which commits come or go. The old position stays in the branch reflog.
- Cherry-pick onto a branch. Right-click a commit, "Cherry-pick onto Branch", or use the button in "Where did this go". The result is built on a
  copy, so the sheet knows before you press anything whether it applies cleanly, lists the files with the reason for each conflict, and nothing in
  your working tree or the checked-out branch is touched. You choose to stay where you are or check the branch out afterwards, and whether the
  "(cherry picked from commit …)" line is added. A conflict is never left half done: the sheet offers to check the branch out instead.
- Merge now opens a sheet with a trial merge first: conflicts (and which files), what comes in, whether your uncommitted files overlap, whether
  staged changes would block a merge commit, and the choice between fast-forward and always a merge commit.
- All three use the extension's own wording and logic, compared with its code on 18 repository cases.

## Changed in beta 7

- Where did this go. Right-click a commit in the graph and choose "Where Did This Go?…". A sheet tells the story of that commit: the
  branch it was written on, the merge or pull request that brought it into the main branch, the other branches it reached, the first tag
  that has it (or that no release has it yet), the branches that have it and the ones that do not, with a Copy as text button. It reads
  only your local history and follows the extension's wording exactly (checked against its own code).
- Commit messages and pull request text by an assistant. A sparkle button next to Commit, in the window and in the notch, asks the assistant
  you picked for a message for what is staged (or for the amended commit), and the form of a new pull request has a Write button. Settings,
  Git, picks Claude, OpenAI, Gemini, GitHub Copilot (the default) or a command of your own, with a model and a tool path kept for each. The
  command line tool of each does the work (`claude`, `codex`, `gemini`, `copilot`), with its own sign-in. Before sending, a dialog says what
  goes out and to whom; for a commit message that is the staged changes, never lock files, minified files or files that may hold secrets, and
  the subjects of the last 12 commits. "Send, and do not ask again" switches the question off, and picking another assistant switches it back
  on. The tool runs in an empty folder that is deleted afterwards. How far each tool can be kept to text differs, and Settings says so: Codex
  and Gemini have no switch to turn their tools off. With OpenAI, Gemini and Copilot the prompt is visible in the process list while the tool
  runs.
- GitHub sign-in. A token that needs single sign-on now has an "Authorize token for SSO…" button (Settings, Accounts, the account menu and
  the pull requests note) that opens the page GitHub gave for that token, or your token list. Settings, Accounts, also takes an OAuth app
  client ID: once set, the sign-in page offers "Sign in with <host> in the browser" (GitHub's device flow: a code to approve on GitHub, through
  your organisation's single sign-on). It needs an OAuth app you register yourself (Developer settings, OAuth Apps, tick Enable Device Flow).
  The token from either route goes to the Keychain as before, and the inbox works with it.
- GitHub Enterprise: the Host field takes `github.com`, a `<tenant>.ghe.com` host or a self-hosted server. One host is signed in at a time.

## Changed in beta 6

- Release notes. Right-click a branch, a remote branch or a tag in the graph and choose "Release Notes since Here…". The sheet writes the
  commits between two refs as Markdown, grouped by pull request (titles come from the merge commits), by author or not at all, with
  optional hashes, authors and message bodies. Pick other refs for either end, switch between the Markdown and a preview, then Copy
  Markdown or Save…. It follows the extension's output exactly (checked against its own code).
- Changes tab: with the diff panel open, the commit message box is a flat bar under the list instead of a card floating over the rows in
  the middle of the screen. Without a diff it is the floating card as before.

## Changed in beta 5

- Interactive rebase. Right-click a commit or a branch in the graph and choose "Interactive Rebase <branch> onto This…". A sheet lists the
  commits of the branch, newest first. Pick, Reword, Edit, Squash, Fixup or Drop for each (menu, or select a row and press P, R, E, S, F, D),
  drag a row to move it, and write a new message with the text button on a reworded row or on the commit a squash melts into. The sheet tries
  the plan on a copy before it starts and says where git would stop. Start Rebase runs `git rebase -i` with your plan, keeps the old branch as
  `<branch>-before-rebase` (an option) and stashes local changes (an option). An edit stop or a conflict leaves the rebase open: continue or
  abort it in the Changes tab as for any rebase.

## Changed in beta 4

- A selected row in the pull request and inbox tables shows white text and icons, which are readable on the accent colour.
- Ages read "now", "12 min", "3 h", "Yesterday", then the date ("Dec 10", with the year when it is another one). No days, weeks or months. In a
  sentence: "12 min ago", "yesterday", "on Dec 10".
- Notch: the count of running checks ("9/12") and the date column no longer wrap, and the Inbox tab has an Unread and All notifications switch.

## Changed in beta 3

- Shortcuts follow the sidebar: ⌘1 Needs you, ⌘2 Unread, ⌘3 Graph, ⌘4 Changes, ⌘5 Compare.
- A first-run guide, six short steps with a button that goes to each part. It is in the Help menu as Welcome Guide.
- Settings is panes: General, Notch, Notifications, Git (diff, hover cards, force push), Accounts (who is signed in, token end, sign out),
  Repositories (add and remove) and Shortcuts (a read-only list).
- File trees (Changes, commit details, Compare, the pull request inspector): ↑ ↓ move, Return or Space opens a file or folds a folder,
  ← → fold and unfold. A ring shows the row the keyboard is on.
- VoiceOver reads graph rows, file rows and folder rows as sentences, with actions.

## Changed in beta 2

- Menus and keyboard: Go (⌘R refreshes pull requests and inbox, the numbers changed in beta 3) and Git (⌥⌘F Fetch,
  ⌥⌘L Pull, ⌥⌘P Push, Undo and Reflog, Branch Health). ⌘O opens a repository.
- A notification about a pull request now has the conversation panel under the Inbox table, as the Pull requests places do.
- VoiceOver labels on the icon-only buttons of the diff, the panel, the search bar, the branch list, Compare and the notch.
- Settings, General: the Gravatar switch and the menu bar icon switch ("Show Git Atlas in the menu bar", and "Hide it until something needs me") moved up here from the bottom.
  Switching it off removes the icon at once, checked live. General (appearance, open at login) and Diff (layout, colours) came in a late build of beta 1.

## What is in

- Window: Graph, Changes, Compare, branches, remotes, tags, stashes, pinned commits, Fetch, Pull, Push, reflog undo, branch health, search and
  view options, context menus and hover cards, file diffs (top/bottom or side by side).
- Pull requests and Inbox with the table, the inspector (checks, files as a tree) and, under the table, the pull request as GitHub renders it
  or a file's diff.
- Notch (drawn on a Mac without one), activities, notifications, the menu bar item, widgets, `gitatlas://` links.
- Settings (gear in the notch, or the app menu): appearance, open at login, notch, activities, diff colours and layout, hover cards, force
  push, pictures, menu bar item.

## What is not in

- GitHub sign-in as a GitHub App (it cannot read notifications). Two hosts signed in at once is not planned: one host at a time, by decision.
- From the Settings board: "Repository: Last used or Pick for me" in Notch (it needs Accessibility to follow the front window), the host of each
  repository in the list, and "Add account" (one host at a time, by decision).
- From the extension: greying out the branches that already have a commit in "Cherry-pick onto Branch".

## Not checked by the one who built it

- Beta 10: the three hints were seen on the right rows in my test copy, set by a launch option. A real drag with the pointer was not done, so
  whether the hint follows the pointer from row to row, and goes away on a cancelled drag, is still to see.

- Beta 9: the focus and compare lines, the dimming and the tint were seen in my test copy; nothing was clicked. The menu entries ("Focus on This
  Branch", "Select for Compare"), ⌥ click and the P key were not pressed, the folder scan dialog was not opened, and the refresh pickers were not
  watched over time. The Live Activities switches were seen but not tried with a real activity.

- The move, cherry-pick and merge sheets were seen open through launch options. The menu entries and the confirm buttons of the new sheets
  were not pressed; the actions behind them are tested on real repositories. The "Cherry-pick onto Branch" menu does not grey out branches
  that already have the commit (the sheet says so instead).

- Assistants: each was run through the app with a stand-in tool. Copilot's tool also had one real call with a made-up prompt, before the other
  assistants were added. The real tools of Claude, OpenAI and Gemini were not run, no real model name was tried, the consent dialog was not
  looked at (it is a system alert), and what a tool says when it is not signed in is unknown.
- The browser sign-in was run against a local stand-in server only. Whether a `<tenant>.ghe.com` host serves the device flow at the same
  paths on its web host is an assumption.

- The keyboard in the file trees and the VoiceOver reading: built and compiled, never used. The guide's fourth step and the Shortcuts pane of Settings
  were seen; the other panes were not.

- The hardware notch (only the drawn one was seen), a second display, plugging displays in and out on the real notch.
- Right-click menus and hovers (checked through the code, never seen).
- The pull request conversation against real GitHub: the query was only run against a local stand-in. If the panel shows an error, that
  message is what to send back.
- Notification banners, the widget gallery, Control Center controls, Live Activity in the menu bar.
- VoiceOver, very large repositories (thousands of commits), very large pull requests.

## Sending feedback

One list is best: what you did, what you saw, what you expected. Screenshots help. The panel and sign-in errors are written in plain words,
copy them as they are, never the token.
