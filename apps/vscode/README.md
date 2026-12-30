# Git Atlas

A git graph for VS Code. Every local and remote branch in one view, with commit details, your current modifications, a comparison of any two refs, a search over the whole history, a merge preview, release notes, an undo with the reflog, branch cleanup, hover cards, a cherry-pick that needs no checkout, an interactive rebase editor, commit messages written by Copilot, and your GitHub pull requests, their conversation, files and checks, and your inbox. It lives in the secondary side bar, next to Copilot Chat and GitLens, and the same view opens as a full editor tab when you want more room.

The screenshots are in the Get Started walkthrough, on the Welcome page or from the command `Git Atlas: Open Walkthrough`. VS Code only shows images on an extension's details page when they come from a public https address, so they are not repeated here. The files are in `media/screenshots`.

## Install

- **Visual Studio Marketplace.** Search for Git Atlas for VS Code by anoerak in VS Code's Extensions view, or open [its page](https://marketplace.visualstudio.com/items?itemName=anoerak.git-atlas-vscode) and press Install.
- **Open VSX**, for editors that use it instead of the Marketplace, such as VSCodium: search for Git Atlas for VS Code by anoerak in the Extensions view, or open [its page](https://open-vsx.org/extension/anoerak/git-atlas-vscode).
- **A `.vsix`.** Download the file of a `vscode-v*` release from [GitHub Releases](https://github.com/Anoerak/git-atlas/releases) and run `code --install-extension <file>.vsix`, or choose `Extensions: Install from VSIX...`.

The extension id is `anoerak.git-atlas-vscode`. Older `.vsix` files had other ids: `local.git-atlas` (0.8.x and older) and `anoerak.git-atlas` (the file of the 1.0.0 release on GitHub). If you have one of them, uninstall it first: both would register the same commands. See the changelog.

## Details

### Where it lives

- **Secondary side bar.** Toggle the bar with Cmd+Option+B (VS Code's own shortcut) and pick the Git Atlas tab. The view adapts to the width of the bar.
- **Editor tab.** The expand button in the toolbar, or the command `Git Atlas: Open in Editor Tab`, opens the wide layout: a refs navigator on the left, the commit table in the middle and the details on the right.
- **Branch list.** In the editor tab the refs navigator on the left can be folded into a slim rail: the button in the Branches header hides it and the rail brings it back. Below 1000 px wide it folds by itself, so the graph keeps its room. Once you choose, the choice is kept for the workspace and the width no longer decides.

- **Full screen.** The Git Atlas button at the left of the status bar, or the command `Git Atlas: Toggle Full Screen`, opens the graph in an editor tab and hides both side bars. The same button leaves full screen, as does closing the tab. VS Code does not tell an extension which side bars were open, so leaving shows both. The setting `gitAtlas.statusBar.enabled` hides the button. Git Atlas starts when VS Code finishes starting, so the button is there before you open the view.

The side bar and the editor tab are the same view and share the selected repository, filters and selection.

### Settings panel

The gear in the toolbar opens the settings panel. In the editor tab it takes the right column and the graph stays visible, so a change shows at once. In the side bar it takes the whole view. Every option is a switch, a number or a choice, and Escape or the cross closes it.

- **View**, saved for the workspace: remote branches, tags and stashes, the branch list (Auto, Shown or Hidden) with the width it folds below, **Changed files** (List or Tree), and, when several repositories are open, **Open with**: the repository to show when VS Code starts, or the one you used last. The last repository you switched to is also remembered across restarts.
- **Graph**: commits per page, relative or absolute dates, the table columns (author, date, commit), Gravatar pictures, and the hover cards with their delay. These are VS Code settings, so they apply to every workspace.
- **Pull and fetch**: fetch before pull, stash before pull, pull tags, allow force push, fetch automatically and its interval. These are the built-in Git settings, shared with Source Control.
- **Interactive rebase**: whether uncommitted changes are put away first, and whether the old branch is kept as a backup. These are the defaults of the confirmation dialog.
- **Pull requests**, **Inbox** and **Alerts**: where the pull requests come from, the sections and their order, how long until one counts as old, how often GitHub is read, whether authors and bots show, the status bar count, and which events raise a message. The lists (extra repositories, hidden ones, organizations, events) are rows of chips with an Add button. A notice shows when PR Overview is also installed.
- **Copilot**: the commit message button, whether Git Atlas asks before sending, and the model.
- **Window**: the status bar button.
- **Reset to defaults** asks first, then puts the Git Atlas options and the view preferences back. The Pull and fetch options belong to Source Control and stay as they are. The links at the bottom open the editor tab, full screen, refresh, the repository picker, the walkthrough and VS Code's own settings editor.

### Tooltips

Every button, tab and toggle has a tooltip that shows after a short pause. Git Atlas draws it itself, because the native tooltip was not showing inside the VS Code webview. It also shows when a control is reached with the keyboard.

### Graph

- All local branches, remote branches, tags and stashes, drawn as coloured lanes. Branch, remote, tag and stash badges sit on the commit they point at, and a cloud mark means the local and remote branch are on the same commit.
- The uncommitted changes appear as the first row, linked to HEAD.
- Filters: all branches or a chosen set, and switches for remotes, tags and stashes. They are remembered per workspace.
- Search (Cmd/Ctrl+F) over the whole history, not just the loaded rows. See Search below.
- Large histories load in pages (`gitAtlas.graph.pageSize`) as you reach the end of the list.
- Arrow keys move the selection. `B` creates a branch at the selected commit, `T` creates a tag, `P` pins it, Cmd/Ctrl+C copies the hash and Escape clears a kept focus.
- The toolbar and the table adapt to the width. Toolbar labels turn into icons, and controls that still do not fit move to a second line, so none is out of reach. The table drops the commit hash, then the date, then the author name (the picture stays) and finally the author, so the description keeps its room. Every button has a tooltip, and the author and date cells carry the full name and time.
- The refs navigator (editor tab) lists branches with their ahead and behind counts and a merged mark, remotes grouped under their remote, tags and stashes. A branch can be hidden from the graph with the eye button.

### Search

Cmd/Ctrl+F, the search box in the toolbar, or the command `Git Atlas: Search Commits` opens the search over the whole history of the branches you are showing. Pick what to look in:

- **Message**: the subject and body.
- **Author**: name or email.
- **Hash**: a full or abbreviated hash, found even when the commit is older than the loaded graph.
- **Content**: commits that added or removed the text (`git log -S`, or `-G` with the regular expression toggle).
- **File**: commits that touched a file whose path contains the text.

Case and regular expression toggles sit in the box. In the editor tab a filter row adds author, date range (week, month, three months, year), path and branches. Each result shows the matching line, the path and line number for content and file searches, the author, the date and the hash. Selecting a result shows its commit; in the editor tab it also loads the graph down to that commit and selects it there. In the side bar a result older than the loaded graph has a **Load graph to here** button. The files that made a content or file search match are marked **match** in the commit details. Up to 200 results are shown, with a note when there are more. Arrow keys move through the results, Enter reveals the selected one and Escape closes the search.

### Avatars

Author pictures come from Gravatar. Authors without one get their initials on a colour that stays the same for that person. The lookup uses a SHA-256 hash of the commit's author email, so Gravatar sees that hash and your IP address, never the address itself. Pictures are the only thing the view loads from the network, and only from `gravatar.com`. Turn it off with `gitAtlas.avatars.gravatar`; it takes effect straight away, with no reload.

### Commit details

Subject, body, author, date, hash and parents, then the changed files with added and removed lines, as a list or a tree. Clicking a file opens VS Code's own diff editor for that file at that commit. The files of a merge commit are diffed against its first parent.

### Working changes

Staged, unstaged and untracked files with per-file and per-section stage, unstage and discard. A commit box with amend, a stash button, and the stash list with apply, pop and drop. Commit hooks run as in a terminal: while they run the box says so, and when one stops the commit the notice shows the last lines of its report, with a Show output button for the whole text. When a merge, rebase, cherry-pick or revert stops on conflicts, a banner offers continue and abort.

### File lists as a tree

Commit details, Compare and Changes list their files either flat or as a tree; the **List** and **Tree** buttons at the top of a list switch, and the choice is remembered for the workspace (also under Changed files in the settings panel). In a tree:

- Folders come first, then files, each by name. A folder that holds only one folder is shown as one row, such as `packages/web/dashboard`.
- Click a folder to fold or unfold it, or focus it and press Enter or Space; the right arrow unfolds and the left arrow folds. The chevron turns, and a folded folder shows its file count and the added and removed lines of everything inside it. A folded folder that holds the selected file is marked as selected.
- The button next to List and Tree folds every folder of the list at once, or unfolds them all when they are all folded. In Changes one set of buttons sits in the header of the first group and covers all groups.
- In Changes a folder has its own stage, unstage and discard buttons that act on every file inside it.
- Folds are kept while Git Atlas is open, per list, so a folder you fold in one commit stays folded in the next. They are not saved across restarts.

The Files panel of the rebase editor has the same List, Tree and fold buttons. It starts from the choice you saved and its own switch is not saved back; its folds are kept while that editor tab is open. A squashed result lists paths only, so its folders show no line counts.

### Compare

Pick a base and a target (branches, remotes, tags or commits) and choose how to compare them:

- **Tips**: the two ends as they are now.
- **Since merge base**: only what the target changed since the branches diverged.
- **Working tree**: a ref against what is on disk.

The result shows the commits ahead and behind, the changed files with a change bar, and each file opens in the diff editor. Right-click a commit, or Option-click it, to select it for a comparison.

A banner above the commits says whether merging the target into the base would conflict. When it would, it names the conflicting files, and those files come first in the changed files list with a red C. It is information only and is not shown against the working tree. The notes button next to the modes opens the release notes for the two refs.

### Merge preview

Choosing a merge from a menu opens a dialog first. It lists how many commits come in and how many files change, which files would conflict, whether your uncommitted changes overlap with the files the merge touches, and the incoming commits. You choose fast-forward when possible or always create a merge commit, and the button reads **Merge, then resolve N conflicts** when there are conflicts.

Git does not create a merge commit while anything is staged, even in unrelated files, so the dialog says so and keeps the button off until you commit, stash or unstage. A fast-forward only minds the files it changes. The check uses `git merge-tree` and touches nothing in the repository: no index, work tree or ref changes until you press Merge. It needs git 2.38 or newer. With an older git the dialog says it cannot preview and you can still merge.

### Release notes

Right-click a tag, a local branch or a remote branch and choose **Release notes since here...**, or press the notes button in Compare. The dialog builds Markdown for the commits the second ref has and the first does not:

- **Group by** pull request, author or nothing. A pull request is a merge commit with the commits it brought in under its title, taken from the pull request merge message, or from the branch name when the message has none. Commits made directly on the branch go under Other changes.
- **Each line shows** the short hash, the author name and optionally the commit body.
- **Markdown** shows the text and **Preview** renders it. **Copy Markdown** puts it on the clipboard and **Open in editor** opens it as an untitled Markdown document.

At most 2000 commits are included, and the dialog says so when the range is longer.

### Commit messages with Copilot

The sparkle button in the commit box writes a message from what is staged, with GitHub Copilot. It needs Copilot signed in, and VS Code may ask once whether Git Atlas may use it.

- **What is sent.** The staged diff and the subjects of your last 12 commits, so the message follows your style. Lock files, minified files and source maps, `.env` files, keys, certificates and credential files are never sent: only their names are, marked "changes not shown". If everything staged is of that kind, nothing is sent and the button says so.
- **Asked first.** By default a dialog lists what will be sent, with its size, before each request. "Send, and do not ask again" switches the question off; the setting `gitAtlas.commitMessage.confirmBeforeSending` brings it back.
- **Large changes.** The diff is cut to fit the model, each file to a few thousand characters, and the prompt says how many files did not fit.
- **Amend.** With "Amend previous commit" ticked, the message describes the whole commit, and the current message is part of the prompt.
- **Your text is not lost.** The message goes into the box as typing would, so Cmd/Ctrl+Z brings back what was there.
- **Model.** Automatic uses the first model Copilot offers. Choose another in the settings panel or with `gitAtlas.commitMessage.model`, a model family such as `gpt-4.1`. The button can be switched off with `gitAtlas.commitMessage.enabled`.

### Undo and reflog

The Tools button in the toolbar (the three dots) opens **Undo last action** and **Reflog**. The same are in the command palette and in the view's menu.

- **Undo last action** reads the reflog of HEAD and takes back the latest move. A commit or an amend is undone with a soft reset, so the changes stay staged, exactly as before the commit. A merge, pull, reset, cherry-pick, revert or finished rebase goes back to where HEAD was before, with a keep reset, which refuses rather than lose local changes. A checkout switches back. The button names the action it will undo, and asks before it does. It refuses while a merge, rebase, cherry-pick or revert is in progress.
- **Reflog** lists every move of HEAD, newest first, with its kind, hash and time. **Restore** puts the branch back to an entry (after telling you how many commits would leave it), and **Branch** keeps an entry as a new branch.

Git trims the reflog after 90 days, and after 30 for commits no branch reaches.

### Branch health

Tools, then **Branch health**, lists every local or remote branch against the main branch: the remote's default branch, such as `origin/main`, or a common name such as `main`. Compared with, at the top right, picks another.

- **Status.** Merged (every commit is in the main branch), Gone (the remote branch it tracked was deleted, usually after a pull request), Stale (no commit for 90 days) and Local only (commits that exist nowhere else). A squash merge leaves a branch unmerged for git, so Gone is the sign to look for.
- **Ahead and behind** counts against the main branch need git 2.41. Without it the column is empty.
- **Filters and search.** Show all, Merged, Gone, Stale or Unmerged, or type part of a name. The oldest branches come first.
- **Delete together.** Tick branches, or the box in the header for every deletable branch in view, and press Delete. Git Atlas asks once and names the branches. When some have commits the main branch lacks, the question says so and the button reads "Delete anyway". Afterwards it says where the unmerged local branches were, so `git branch <name> <hash>` brings one back. A branch that gained commits after the list was read is kept.
- **Protected.** The checked out branch, branches checked out in another worktree, `main`, `master`, `develop`, `trunk` and the other usual names, the compared branch, and `release/` branches cannot be ticked.
- **Remote branches.** The Remote tab deletes on the remote, through VS Code's git extension, so your credentials apply. The question says it removes them for everyone.

### Hover cards

Rest the pointer on a commit for about half a second and a card shows the full message, author, date, hash and parents, the first changed files with their added and removed lines, and every branch, remote branch and tag that contains the commit. In the editor tab, a branch in the list has a card too: its last commit, whether it is level with its upstream, how far ahead of or behind the main branch it is, whether merging it would conflict, and its activity over the last 14 days. A card never shows while a context menu is open. `gitAtlas.graph.hoverCards` switches the cards off and `gitAtlas.graph.hoverDelay` sets the delay.

### Focus a branch

Hover a branch badge to light up the commits of that branch and dim the rest. Click the badge to keep the focus. A bar under the list says what is focused, and Escape or the button in the bar clears it.

### View options

The View options button in the toolbar has three switches, saved for the workspace and all off by default:

- **First-parent only** hides the commits that were merged in from other branches and keeps the line of the branch itself. With All branches shown, a merged branch that still exists keeps its own commits, so the difference shows when you pick one branch, such as `main`.
- **Collapse plain commits** folds a run of commits with no branch, tag or merge into one line, such as "2 plain commits". The run length (2 to 9) is adjustable, and Expand on the line opens a run. A selected, pinned or checked out commit is never folded.
- **Date separators** add headings: Today, Yesterday, Last 7 days, then one per month.

The same switches are in the settings panel.

### Where did this go?

Right-click a commit and choose **Where did this go?** The dialog follows the commit through the history: where it was written, which pull request merged it, which branches and tags contain it and which do not, and whether a release has shipped it yet. **Copy as text** puts the answer on the clipboard. It is read-only and worked out from your local history, so fetch first for the latest.

### Cherry-pick onto a branch

Right-click a commit, then **Cherry-pick onto branch** and pick the branch. Git Atlas builds the result on a copy with `git merge-tree` and `git commit-tree` and moves the branch with `git update-ref`, so your working tree and the checked out branch are never touched.

- **Clean result.** The dialog lists the files and the new commit's message. The branch can stay as it is or be checked out afterwards (which needs your uncommitted changes committed or stashed first), and an option adds the original hash to the message, as `git cherry-pick -x` does.
- **Conflict.** The dialog names the files, and nothing is changed. Git Atlas never leaves a half-finished cherry-pick, so it offers to check the branch out and cherry-pick there.
- **Already there.** A branch that contains the commit is greyed out, and one that already has the same change is refused.
- **Checked out branch.** On the current branch it is an ordinary cherry-pick in your working tree.

It needs git 2.40 or newer; with an older git the dialog says so.

### Move a branch

Drag a local branch badge onto a commit, or right-click a commit and choose **Move branch here**. A dialog says whether the move is a fast-forward and lists the commits that are added to the branch or would leave it. The old position stays in the branch reflog, so Undo and Reflog can bring it back. The checked out branch can only move forward; any other branch can also move back or sideways, after a warning that lists the commits that would leave it. A branch's upstream is not touched, so the branch ends up ahead of or behind it.

### Pinned commits

Right-click a commit and choose **Pin commit**, or press `P`, and add a note. A pinned commit shows a pin mark on its row and a strip with the note in the details, with buttons to edit it or unpin. In the editor tab, a Pinned section at the top of the branch list jumps to each one. Pins are kept on your machine for each repository and are never written to git.

### Interactive rebase

Right-click a commit and choose **Interactive rebase <branch> onto this...**, right-click a local branch badge, or run `Git Atlas: Interactive Rebase...` and pick the base. It opens in an editor tab with the commits of the checked out branch that the base lacks, newest first, as a plan.

- **Actions.** Each commit has a Pick, Reword, Edit, Squash, Fixup or Drop button, or press `P`, `R`, `E`, `S`, `F` or `D` on the selected row. Drag a row, or press Alt with an arrow key, to reorder. Enter opens the list of actions. Squash and Fixup melt a commit into the one below it, as git does.
- **Messages.** Reword, and the result of a squash, show a subject and a description on the right. A squash lists the messages it is made from, each with Use this. Leave the text alone and git keeps the original, or combines the messages itself.
- **Rows git does not replay.** Merge commits and commits whose change the base already has under another hash are listed but locked, with the reason. Merges are flattened, as with `git rebase -i` without `--rebase-merges`, which this version does not offer.
- **Conflict check.** Every change to the plan is replayed on a copy with `git merge-tree`, so before you start you see where git would stop and in which files, without touching your working tree. Dragging a row shows what that move would do. This needs git 2.38; without it the editor still works and says it cannot check.
- **Autosquash.** The switch in the toolbar moves `fixup!` and `squash!` commits next to the commit they name, as `--autosquash` does. It starts from `rebase.autoSquash` and is available while the plan is unchanged.
- **Start.** A dialog summarises the plan, repeats any stop it expects and offers two options: put uncommitted tracked changes away and bring them back afterwards (untracked files stay where they are), and keep the old branch as `<branch>-before-rebase`. If commits are already on the branch's upstream it says the branch needs a force push afterwards, and a button turns on `git.allowForcePush`.
- **How it runs.** Git Atlas writes the plan as the todo of a real `git rebase -i`, so hooks, signing and conflicts behave as in a terminal. A message you wrote is set with an amend right after its commit, so no editor opens. Up to 300 commits above the base are supported, and only with a branch checked out and no other operation in progress.
- **When it stops.** On a conflict, an Edit step or a failing command, the editor tab closes and the Changes tab shows the rebase: a progress bar, the step and the commit it stopped at, and **Continue**, **Skip commit** and **Abort rebase**. Continue waits until the conflicting files are resolved and staged. Abort puts the branch and the stashed changes back.
- **After it.** **Undo last action** takes a finished rebase back to the old tip. A push the remote turns down because the branch was rewritten asks whether to force push, and uses `--force-with-lease`, so it refuses if somebody pushed since your last fetch. That needs `git.allowForcePush`, which VS Code ships off.

### Pull requests and inbox

Two more pages in the same view, next to Git: **Pull requests** and **Inbox**. They replace the PR Overview extension, which they were built from. Switch with the three tabs at the top of the view, or with `Git Atlas: Show Pull Requests` and `Git Atlas: Show Inbox`.

- **Sign in.** Git Atlas uses the GitHub account of VS Code, with the `repo` scope, so single sign-on and GitHub Enterprise hosts behave as they do for the GitHub Pull Requests extension. `Git Atlas: Sign In Again` renews the session after a single sign-on authorization.
- **Pull requests.** Your pull requests, the ones waiting for your review and the ones waiting on others, drafts and the ones without an update for 30 days, in a table that sorts by number, title, repository, author, review, checks or update. The groups on the left (Needs you, Yours, Drafts, All open) and the repository list narrow it, and so do the filters above it: repository, author, review state and checks. A free text box matches title or number. The status line counts what needs you.
- **Details.** A pull request opens its details beside the list (below it in the side bar): the branch it merges from and into, review and check state, the reviewers and what each said, every check with its duration, the changed files as a tree with their totals, labels and dates. **Open conversation** opens the pull request page described below. **Open pull request** (in the right-click menu and on double-click) opens it in the GitHub Pull Requests extension when its repository is open here and that extension is installed, in the browser otherwise. **Show in graph** finds the branch in the graph and focuses it, and **Check out** switches to it. Both need the repository to be open in Git Atlas.
- **In the graph.** A branch whose pull request is open carries a chip with its number and check state, and the commit panel shows a card for it.
- **Inbox.** Your GitHub notifications, grouped by day (or by repository, or not at all, with the Group by chip), with the unread ones in bold and a dot. Hover a row for **Mark as read**, **Mark as done** and **Mute**; Done takes effect on GitHub after six seconds, so the **Undo** in the toast works, and closing the window sends it at once. Mute tells GitHub to stop notifying you about that thread, and it cannot be undone from here. The check mark in the toolbar marks everything read, after asking.
- **Right-click** a pull request for open, open on GitHub, show in graph, check out, compare with the main branch, copy link, reference or branch name, and to filter to its repository or author.
- **Alerts.** The number of pull requests and notifications that need you shows as a badge on the Git Atlas icon and in the status bar. Messages for something new (a review request, failing checks, requested changes, an unread notification) are off by default; switch them on in the settings panel, where you also choose which events raise one.
- **Repositories.** The ones open in Git Atlas, by their `origin` remote or every remote, plus the ones you add (`Git Atlas: Add Pull Request Repository...`), minus the ones you hide. Organizations add every pull request you take part in there.
- **If PR Overview is still installed**, the settings panel says so, because both extensions would raise the same badge, bell and messages. **Import its options** copies its `prOverview.*` settings once; uninstall PR Overview afterwards. Its saved filters and folds are not carried over.

#### The pull request page

**Open conversation** (or the first item of the right-click menu) replaces the list with the pull request itself, in the same view. **Pull requests** at the top left, or Esc, goes back to the list and the row you came from. The bar has Show in graph, Check out, Open on GitHub, a menu with the copy actions, Refresh and the settings. In the side bar the buttons keep only their icons, and the tabs lose theirs.

- **Conversation.** A strip tells what stops the merge (checks running or failed, a review required or changes requested, conflicts with the base branch, with **Preview merge** opening the Compare tab against it), then the description, the commits pushed, the comments and the reviews in the order they happened. A review comes with the comments it left on the diff, each shown with the lines of code it is about, its replies and whether the thread is resolved. The side column lists reviewers and what each said, assignees, labels, the checks and the totals of the change. Whoever opened the pull request is marked Author, and GitHub's own role (Member, Contributor, Owner) shows on everybody else.
- **Files changed.** The files as a list or a tree (the same List and Tree choice as everywhere), with their status, totals and a comment badge, and the diff of the selected one, unified or side by side. A file that people commented on is selected first, and its threads sit under the line they are about. A file GitHub sends no diff for (a binary or a very large one) says so and offers **Open on GitHub**.
- **Checks.** Every check, the failed ones first, with its state, how long it ran and a link to its page on GitHub.
- **It is read-only.** Replying, approving and requesting changes open the pull request on GitHub, where your sign-in, two-factor and single sign-on already work. A page that cannot be read (signed out, no access, GitHub down) says why and offers **Sign in** and **Try again**, and the rest of the pages stay usable.
- **What GitHub sends is not trusted.** Descriptions and comments are rebuilt from a short allow-list of tags and attributes: no scripts, frames, forms, styles or event handlers, and links and images only to `https` or `http` web addresses (images `https` only, fetched without a referrer). GitHub itself rewrites the images of a comment to go through its image proxy, so that is where they come from in practice; Git Atlas does not check the host of an image. A link in a comment opens in your browser, never inside the view.

### Context menu

Right-click a commit for checkout (detached), create branch, create tag, merge, rebase, interactive rebase, cherry-pick, cherry-pick onto another branch, move a branch here, revert, reset (soft, mixed or hard), compare, where did this go, pin, copy hash or message, and open on the remote. Right-click a branch, remote, tag or stash badge for the actions that fit it (checkout, merge, rebase, rename, delete, push tag, release notes, apply, pop, drop, copy name). Rebase, cherry-pick, revert, hard reset, discard, delete, drop and abort ask for confirmation first.

### How it talks to git

Fetch, pull and push go through VS Code's built-in git extension, so credentials, SSH agents and sign-in prompts behave exactly as they do in Source Control. Everything else runs the `git` command line in the repository, with optional locks off so Git Atlas never blocks your other tools. The graph refreshes when the built-in Git extension reports a change in the repository. The pull and fetch options of the settings panel are the built-in Git extension's own settings (`git.fetchOnPull`, `git.autoStash`, `git.pullTags`, `git.autofetch`, `git.autofetchPeriod`), which it applies when Git Atlas pulls or fetches.

Pull checks that you are on a branch with an upstream first. When both sides have new commits it asks whether to merge or rebase, instead of failing. A push the remote turned down says to pull first, unless the branch was rewritten here, in which case it offers a force push with lease. A failure from git shows the line that says what went wrong, such as the files your local changes would overwrite. When a hook stops a command, the notice shows the last lines of the hook's report without its colour codes, and Show output opens the full text in the Git Atlas output. Hooks that ask for input cannot be answered from here, because they get no terminal.

### Commands

| Command | Does |
| --- | --- |
| `Git Atlas: Focus Git Atlas` | Reveals the side bar view |
| `Git Atlas: Open in Editor Tab` | Opens the wide layout in an editor tab |
| `Git Atlas: Toggle Full Screen` | Opens the graph in an editor tab with both side bars hidden, or leaves full screen |
| `Git Atlas: Refresh` | Reloads the graph, refs and status |
| `Git Atlas: Open Walkthrough` | Opens the Get Started walkthrough with the screenshots |
| `Git Atlas: Select Repository...` | Switches repository in a multi-root workspace |
| `Git Atlas: Fetch All Remotes`, `Pull`, `Push` | Sync with the remote |
| `Git Atlas: Show Working Changes` | Opens the Changes tab |
| `Git Atlas: Compare Branches` | Opens the Compare tab |
| `Git Atlas: Search Commits` | Opens the history search and focuses its box |
| `Git Atlas: Undo Last Action` | Takes back the last move of HEAD, after asking |
| `Git Atlas: Show Reflog` | Opens the reflog dialog |
| `Git Atlas: Show Branch Health` | Opens the branch health dialog |
| `Git Atlas: Interactive Rebase...` | Asks for a base and opens the rebase editor for the checked out branch |
| `Git Atlas: Show Pull Requests`, `Show Inbox` | Opens that page |
| `Git Atlas: Refresh Pull Requests` | Reads pull requests and notifications from GitHub again |
| `Git Atlas: Sign In to GitHub`, `Sign In Again` | Signs in, or renews the session after a single sign-on authorization |
| `Git Atlas: Add Pull Request Repository...`, `Find Pull Request Repositories` | Adds a repository by name, or looks for the ones open in Git Atlas |
| `Git Atlas: Show Git Atlas Output` | Opens the log, where GitHub errors are written |

### Settings

| Setting | Default | Does |
| --- | --- | --- |
| `gitAtlas.graph.pageSize` | `500` | Commits loaded at a time (50 to 5000) |
| `gitAtlas.graph.dates` | `relative` | `relative` (2h ago) or `absolute` (Dec 15, 06:51 PM) dates in the graph |
| `gitAtlas.graph.columns` | `["author", "date", "hash"]` | The columns of the table in the editor tab |
| `gitAtlas.graph.hoverCards` | `true` | Show a card with details when the pointer rests on a commit or a branch |
| `gitAtlas.graph.hoverDelay` | `500` | Milliseconds the pointer rests before a card shows (100 to 2000) |
| `gitAtlas.avatars.gravatar` | `true` | Show Gravatar pictures for authors, with initials as the fallback |
| `gitAtlas.statusBar.enabled` | `true` | Show the Git Atlas button at the left of the status bar |
| `gitAtlas.rebase.autostash` | `true` | Put uncommitted changes away before an interactive rebase and bring them back afterwards |
| `gitAtlas.rebase.backupBranch` | `false` | Keep the branch as `<branch>-before-rebase` before an interactive rebase |
| `gitAtlas.commitMessage.enabled` | `true` | Show the Copilot button in the commit box |
| `gitAtlas.commitMessage.confirmBeforeSending` | `true` | Show what is sent to Copilot, and ask, before each request |
| `gitAtlas.commitMessage.model` | `""` | The Copilot model family; empty uses the first one Copilot offers |
| `gitAtlas.pullRequests.autoDetect` | `true` | Show the pull requests of the repositories open in Git Atlas, found by their git remotes |
| `gitAtlas.pullRequests.autoDetectAllRemotes` | `false` | Read every remote of an open repository, not only `origin` |
| `gitAtlas.pullRequests.repos` | `[]` | Repositories to watch besides the open ones, as `owner/name` |
| `gitAtlas.pullRequests.excludeRepos` | `[]` | Repositories to leave out; a `*` stands for any characters, as in `owner/*-archive` |
| `gitAtlas.pullRequests.orgs` | `[]` | Organizations whose pull requests you take part in, whatever their repository |
| `gitAtlas.pullRequests.host` | `""` | The GitHub host, such as `github.mycompany.com`; empty uses `github-enterprise.uri` when it is set, `github.com` otherwise |
| `gitAtlas.pullRequests.sections` | all five | The sections of the list, in order: `mine`, `review`, `waiting`, `drafts`, `old` |
| `gitAtlas.pullRequests.staleDays` | `30` | Days without an update after which one of your pull requests counts as old |
| `gitAtlas.pullRequests.refreshIntervalMinutes` | `5` | Minutes between two reads of GitHub; 0 reads only when you ask, on focus or when the repositories change |
| `gitAtlas.pullRequests.showAuthor` | `review` | Where a row shows its author: `review` (in the review list), `always` or `never` |
| `gitAtlas.pullRequests.statusBar` | `true` | Show the count of what needs you in the status bar |
| `gitAtlas.pullRequests.ignoreBots` | `false` | Leave the pull requests of bots out of the review list |
| `gitAtlas.inbox.enabled` | `true` | Read your GitHub notifications and show the Inbox |
| `gitAtlas.alerts.toasts` | `false` | Show a message when something new needs you; the first read after a start stays silent |
| `gitAtlas.alerts.events` | all four | What raises a message: `reviewRequested`, `checksFailing`, `changesRequested`, `unreadNotification` |

### Requirements

- VS Code 1.106 or newer, which is the first version that lets an extension add a view to the secondary side bar.
- The built-in Git extension enabled, and `git` on the path. The merge preview and the rebase conflict check need git 2.38 or newer and the ahead and behind counts of branch health need git 2.41; everything else works with older versions.
- GitHub Copilot, signed in, for the commit message button only. Without it the button reports that Copilot is not available and everything else works.
- A trusted workspace. Git can run code from a repository's own configuration, so Git Atlas stays off in untrusted workspaces.
- A GitHub account signed in to VS Code, for the Pull requests and Inbox pages only. Without one they offer to sign in and the graph is unaffected.

### Dependencies

- **Extension dependency**: the built-in `vscode.git` extension, declared in `extensionDependencies`. It supplies repository discovery, change events and the fetch, pull and push commands. No other extension is needed.
- **Runtime packages**: none. The extension and the view are bundled into `dist/` with esbuild, so the package carries no `node_modules`.
- **Network**: Gravatar, when `gitAtlas.avatars.gravatar` is on, GitHub Copilot, only when you press the commit message button and agree to what is sent, and the GitHub API (GraphQL, REST for the diffs of a pull request and notifications) once you are signed in, and the images of the pull request you open, unless `gitAtlas.pullRequests.autoDetect` is off and no repository is listed.
- **Build tools** (development only): TypeScript, esbuild, sass and `@vscode/vsce`, pinned in `package.json`.

### Not in this version

Inline blame and code lens, file and line history, managing git worktrees, writing a review or a reply to a pull request (the page opens GitHub for that), and AI features other than the commit message. The interactive rebase editor does not rebase merges (`--rebase-merges`), run commands between commits or edit the todo as text.

## Development

Node 24 and npm.

```bash
npm install
npm run build        # development build into dist/
npm run watch        # rebuild on change
npm run typecheck    # extension and webview projects
npm test             # unit tests (parsers, graph layout, formatting, menus, settings, reflog, branch health, the Copilot prompt, the package manifest)
npm run smoke        # actions and readers against real git in temporary repositories
npm run ui           # the real webview served over HTTP on a seeded repository, for browser checks
npm run package      # typecheck, production build and a .vsix
```

To retake the screenshots, start the harness (`npm run ui`) and run `REPO=<harness repository folder> node design/screenshots/capture.mjs`. It needs Google Chrome and uses a throwaway profile, so your own browser is not touched.

To try it in VS Code, run `npm run build`, open this folder in VS Code and press F5, or install the `.vsix` from `Extensions: Install from VSIX...`.

### Project layout

| Folder | Holds |
| --- | --- |
| `src/core` | Pure code with no VS Code or DOM dependency: models, protocol, git output parsers, graph layout, formatting, menu definitions |
| `src/host` | The extension host: git runner and readers, actions, repository registry, webview session, commands |
| `src/webview` | The browser side: state store, rendering, event handling |
| `templates` | The HTML of the view, as `<template>` elements |
| `styles` | SCSS in a 7-1 structure, themed through VS Code's colour variables |
| `test/smoke`, `test/ui` | The smoke suite and the browser harness, with their own VS Code stub |
| `design/mockup` | The scripts that generate the approved mock-up, with its sample history |
| `design/screenshots` | The script that takes the walkthrough screenshots from the harness with a headless Chrome |
| `media` | The side bar icon, the marketplace icon (`icon.png`, rendered from `icon.svg`) and the walkthrough screenshots |

The sample repository used by the harness and the mock-up (`harbor-api`) is invented.
