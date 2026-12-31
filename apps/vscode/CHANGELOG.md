# Changelog

## Unreleased

- **Discard no longer deletes what has taken a file's place.** Bringing a deleted file back removed a folder now at its name, or a file or link where one of its folders was. The same went for an untracked file that had become a folder since it was listed, and for a file added with `git add -N` under a folder that had become a link, even one leading out of the repository. In these cases Discard now says so and discards nothing. A submodule does not stop it.
- **Discard deletes a file added with `git add -N`.** It was left empty and stayed under Changes. A file renamed that way now gets its old name back instead of being emptied, and the question says that new files are deleted. If something now stands in the way of the old name, such as a folder of that name, Discard says so and discards nothing.
- **A file name with `*`, `?` or `[` in it means that one file.** Discard, Stage and Unstage read such a name as a pattern, so discarding an untracked file named `*.rs` also deleted `b.rs`.

## 1.0.2 (2026-12-30)

- **The display name is now "Git Atlas for VS Code".** The extension stores want a name that no other extension has, so the name shown in the Extensions view and on the extension's page changes from Git Atlas. The extension id `anoerak.git-atlas-vscode`, the commands, the settings and the view keep their names, and an editor installs this version as an update of 1.0.1.
- Nothing else changed: no new settings and no new commands.

## 1.0.1 (2026-12-30)

- **The extension id is now `anoerak.git-atlas-vscode`.** Another extension already uses the name `git-atlas`, so the package name is now `git-atlas-vscode` and the file is `git-atlas-vscode-1.0.1.vsix`. The display name is still Git Atlas, and the commands, the settings and the view keep their names.
- **Uninstall an older one first.** The `.vsix` attached to the GitHub release 1.0.0 had the id `anoerak.git-atlas` and was never on a store, and the 0.8.x builds had `local.git-atlas`. Uninstall either before you install this one: they would register the same commands and the same view, and an editor does not take one for an update of the other.
- **Saved state starts empty.** Pinned commits, the choices the view saved for a workspace and the saved views of the pull request and inbox pages are kept under the extension id, and VS Code may ask once more to let Git Atlas use your GitHub account. Your `gitAtlas.*` settings are kept.
- Nothing else changed: no new settings and no new commands.

## 1.0.0 (2026-12-30)

- **Git Atlas is on the Visual Studio Marketplace and on Open VSX.** Search for Git Atlas by anoerak in the Extensions view, or open the page of the store your editor uses (the links are in the README), and the editor updates it by itself from then on. Each release on GitHub still carries its `.vsix`, and `Extensions: Install from VSIX...` still works.
- **The extension id changed from `local.git-atlas` to `anoerak.git-atlas`.** If you installed a `.vsix` of 0.8.x or older, uninstall `local.git-atlas` first, then install this version: both would register the same commands and the same view, and an editor does not take one for an update of the other. Your `gitAtlas.*` settings are kept, because they are saved by name. Pinned commits, the choices the view saved for a workspace, and the saved views of the pull request and inbox pages belong to the extension id, so they start empty, and VS Code may ask once more to let Git Atlas use your GitHub account.
- **The manifest names its repository, issue tracker and home page,** so the stores link to them. The package script no longer allows a missing repository.
- Nothing else changed: no new settings and no new commands.

## 0.8.0 (2026-12-22)

- **The pull request page.** **Open conversation** in the details of a pull request (or the first item of its right-click menu) opens the pull request itself in the same view, with three tabs. **Conversation** has a strip of what stops the merge (checks, review, conflicts, with **Preview merge** opening Compare against the base branch), the description, the commits pushed, the comments and the reviews in the order they happened, each review with the comments it left on the diff, and a side column with reviewers, assignees, labels, checks and the totals. **Files changed** lists the files as a list or a tree and shows the diff of the selected one, unified or side by side, with the review threads under the lines they are about and a comment badge on the file; the first file people commented on is selected. **Checks** lists every check, failed ones first, with its duration and a link to GitHub. Pull requests at the top left, or Esc, goes back to the list.
- **More in the details panel.** The branch it merges from and into, the reviewers and what each said, every check with its duration, and the changed files as a tree with their totals. The buttons stay pinned to the bottom of the panel while the checks and files scroll. The primary button is now **Open conversation**; **Open pull request** (the GitHub Pull Requests extension, or the browser) stays in the right-click menu and on double-click.
- **Mute.** A thread in the Inbox can be muted from its hover buttons, its right-click menu or the icon next to Done in its details: GitHub stops notifying you about it. It also marks the thread done, and it has no Undo.
- **Read-only on purpose.** Replying, approving and requesting changes open the pull request on GitHub. A page that cannot be read (signed out, no access) says why and offers Sign in and Try again, and the other pages keep working. In the side bar the buttons keep only their icons and the tabs lose theirs.
- **What GitHub sends is not trusted.** The HTML of descriptions and comments is rebuilt from an allow-list of tags and attributes, so there are no scripts, frames, forms, styles or event handlers, and links and images only to web addresses. A link opens in the browser. The host now refuses to open anything but `http` and `https` addresses for a pull request. Images are fetched over `https` without a referrer, and the Content Security Policy of the main view allows `https` images for that; the rebase editor page is unchanged.
- **Limits.** A diff is cut at 4,000 lines per file, a file GitHub sends no diff for (a binary, a very large one) says so, and the file list reads up to 500 files and the diffs up to 1,000, and past that the header still counts every file but the list stops. The conversation reads the first 50 comments, 50 reviews and 30 review threads (20 comments each) and says how many more there are on GitHub.
- No new settings and no new commands. The Get Started walkthrough has a new step, and the pull request screenshots were retaken.
- The `pr-overview` extension itself is unchanged.

## 0.7.0 (2026-12-22)

- **Pull requests and Inbox, inside Git Atlas.** Two more pages in the same view, next to Git, reached with the three tabs at the top or with `Git Atlas: Show Pull Requests` and `Show Inbox`. They bring in everything the PR Overview extension did, so one extension is enough: your pull requests, the ones waiting for your review, the ones waiting on others, drafts and the old ones, with CI and review state; your GitHub notifications; sign-in through VS Code's GitHub account (single sign-on and GitHub Enterprise hosts included); the badge on the Git Atlas icon and the status bar count; and the optional messages for something new.
- **A real table instead of a tree.** The list sorts by number, title, repository, author, review, checks or update, narrows by group (Needs you, Yours, Drafts, All open), repository, and the Repository, Author, Review and Checks filters, and has a text box for title or number. In the side bar it becomes two-line rows with the details below. The columns drop out, the repository first, as the page gets narrow.
- **Pull request details and actions.** Open pull request (in the GitHub Pull Requests extension when the repository is open here and that extension is installed, in the browser otherwise), Open on GitHub, Show in graph, Check out the branch, Compare with the main branch, copy link, reference or branch name, and filter to the repository or the author, from the details or the right-click menu.
- **Pull requests in the graph.** A branch with an open pull request carries a chip with its number and check state, and the commit panel shows a card for it with the same buttons. Show in graph switches to the repository if needed and focuses the branch.
- **Inbox.** Notifications grouped by day by default (or by repository, or not at all, with the Group by chip), unread ones in bold with a dot, filters for reason, type and repository, and the Unread, Participating and All tabs. Hover a row for Mark as read and Mark as done. Done waits six seconds so Undo in the toast works, and closing the window sends it at once. The check mark in the toolbar marks everything read, after asking.
- **Settings.** New Pull requests, Inbox and Alerts groups in the settings panel with every option of PR Overview as `gitAtlas.pullRequests.*`, `gitAtlas.inbox.enabled` and `gitAtlas.alerts.*` (15 options). The lists are rows of chips with an Add button. If PR Overview is also installed the panel says both would raise the same badge and messages, and offers to import its `prOverview.*` options once. Its saved filters and folds are not carried over; uninstall it afterwards.
- **Differences from PR Overview.** Repositories come from the repositories open in Git Atlas, not from the workspace folders. The details show the check counts, review and merge state, labels and dates GitHub returns for the list, not a per-check list. There is no Mute, and Mark all marks everything read rather than done. The conversation page, the files of a pull request and per-check details are not in this version.
- 15 new settings and 8 new commands (Show Pull Requests, Show Inbox, Refresh Pull Requests, Sign In to GitHub, Sign In Again, Add Pull Request Repository..., Find Pull Request Repositories, Show Git Atlas Output). The Get Started walkthrough has a new step for the pull requests, and the screenshots were retaken.
- The `pr-overview` extension itself is unchanged.

## 0.6.3 (2026-12-16)

- **Fixed: a long branch name ran out of the right-click menu.** Rows such as "Merge into <branch>...", "Rebase <branch> onto this..." and "Reset <branch> to here", and the branch names listed in the Cherry-pick onto branch and Move branch here submenus, were wider than the menu and covered the graph behind it. A name that does not fit is now shortened from the middle, so both its start and its end stay readable, and hovering the row shows the full text. The menu keeps its width.

## 0.6.2 (2026-12-16)

- **The rebase editor lists files as a tree too.** The Files panel next to the plan has the List, Tree and fold-all buttons of the other lists. It opens with the choice you saved under Changed files, folders fold with a click, Enter, Space or the arrow keys, and a folded folder shows its file count and line totals. A squashed result lists paths only, so its folders show no counts. Folding a folder or switching the view draws only the file list, so a subject or description you are typing is kept. The switch in the editor tab is not saved back to the workspace.

## 0.6.1 (2026-12-16)

- **File trees you can fold.** Commit details, Compare and Changes can show their files as a tree with folders that fold and unfold: click a folder, or focus it and press Enter, Space or an arrow key. A folder that holds only one folder is one row, a folded folder shows its file count and totals, and a fold-all button folds or unfolds every folder of a list. The Changes tab now has the List and Tree buttons too, and a folder there has stage, unstage and discard buttons for all its files. The choice is remembered per workspace and is a new row in the settings panel, Changed files (default List).
- **Quieter outlines.** Buttons, fields, count pills and dividers were drawn with the theme's panel border, which some themes make a loud color (an orange outlined everything). They now use a thin neutral line taken from the text color. Fields still use the theme's own input border when it has one, and high contrast themes keep their contrast border.
- **Fixed: the Compare summary cards covered the conflict banner.** The cards shared a class name with the hover cards added in 0.5.0 and were taken out of the layout.
- **Fixed: a long branch name in the section headers of Compare, such as "Only on <branch>", wrapped into the line above.** It now ends in an ellipsis, with the full name in the tooltip.
- The Get Started walkthrough has a new step for the file tree, and the screenshots were retaken.

## 0.6.0 (2026-12-16)

- **Interactive rebase editor.** Right-click a commit or a local branch and choose Interactive rebase, or run `Git Atlas: Interactive Rebase...`. An editor tab lists the commits above the base as a plan: Pick, Reword, Edit, Squash, Fixup or Drop for each (keys `P R E S F D`), drag to reorder, and an Autosquash switch. Rewording and squashing show a subject and description to write, with the messages it is made from. Merge commits and commits the base already has are listed but locked.
- **Conflict check before you start.** Each change to the plan is replayed on a copy with `git merge-tree`, so the footer and the rows say where git would stop and in which files, and dragging a row shows what the move would do. Your working tree is never touched. It needs git 2.38.
- **A real rebase.** The plan becomes the todo of `git rebase -i`, so hooks and conflicts behave as in a terminal. A confirmation dialog offers to put uncommitted changes away first and to keep the old branch as `<branch>-before-rebase`, and warns when commits already on the upstream make a force push necessary.
- **Rebase in progress.** When a rebase stops, the Changes tab shows a progress bar, the step and the commit it stopped at, and Continue, Skip commit and Abort rebase. The notice on the other tabs points there. Undo last action takes a finished rebase back.
- **Force push after a rewrite.** A push the remote turns down because the branch was rewritten here (by a rebase or a reset) now offers a force push, after asking, with `--force-with-lease`. It needs VS Code's `git.allowForcePush`, which is also a switch in the settings panel under Pull and fetch.
- New settings `gitAtlas.rebase.autostash` (default on) and `gitAtlas.rebase.backupBranch` (default off), in a new Interactive rebase group of the settings panel.
- The Get Started walkthrough has two new steps, and the other screenshots were retaken.

## 0.5.0 (2026-12-16)

- **Hover cards.** Rest the pointer on a commit and a card shows the full message, author, date, hash, parents, the first changed files with their added and removed lines, and every branch, remote branch and tag that contains it. A branch in the list of the editor tab has a card too: its last commit, whether it is level with its upstream, how far it is ahead of or behind the main branch, whether merging it would conflict, and its activity over the last 14 days. No card shows while a context menu is open. New settings `gitAtlas.graph.hoverCards` and `gitAtlas.graph.hoverDelay` (100 to 2000 ms, 500 by default), also in the settings panel.
- **Focus a branch.** Hover a branch badge to light up the commits of that branch and dim the rest. Click the badge to keep the focus; a bar under the list says what is focused, and Escape or the bar's button clears it.
- **View options.** A new toolbar button opens three switches, saved per workspace and all off by default: First-parent only (hides the commits merged in from other branches), Collapse plain commits (folds runs of 2 to 9 or more commits with no branch, tag or merge into one line, which opens with Expand), and Date separators (Today, Yesterday, Last 7 days, then by month). They are in the settings panel too.
- **Where did this go?** Right-click a commit. The dialog follows it: where it was written, which pull request merged it, which branches and tags contain it, which branches do not, and whether a release has shipped it. It can copy the answer as text.
- **Cherry-pick onto a branch.** Right-click a commit, then Cherry-pick onto branch. The result is built on a copy with `git merge-tree` and `git commit-tree`, so your working tree and the checked out branch are not touched. A conflict names the files and stops: nothing is left half done, and the dialog offers to check the branch out so you can resolve it there. A clean result can stay where it is or check the branch out afterwards, and can add the original hash to the message. It refuses when the branch already has the change. Branches that already contain the commit are greyed out. It needs git 2.40.
- **Move a branch by dragging.** Drag a local branch badge onto a commit, or right-click a commit and choose Move branch here. A dialog says whether it is a fast-forward and which commits are added or would leave the branch; the old position stays in the reflog. The checked out branch can only move forward, any other branch can also move back or sideways after a warning, and a branch's upstream stays where it is.
- **Pinned commits.** Right-click a commit and choose Pin commit, or press `P`, and add a note. Pins show as a Pinned section at the top of the branch list, a pin mark on the row and a strip with the note in the details, with edit and unpin. They are kept on your machine for each repository and are never written to git.
- The Get Started walkthrough has four new steps with screenshots, and the other screenshots were retaken.

## 0.4.1 (2026-12-16)

- **Hooks that stop a commit now say why.** A failing pre-commit hook showed only the first line of its report, often a box border with the colour codes still in it. Git Atlas now removes the escape codes, shows the last lines of the report in the notice, which keeps its line breaks and scrolls when long, and adds a Show output button. The button opens the Git Atlas output, where the full text of the last failed command is kept. The same applies to a pre-push hook, a merge or any other command that fails with a report of its own.
- While a commit runs, the commit box says "Committing..." and "Running hooks and committing...", because a hook can take a while. When the commit fails the message stays in the box, so you can fix the problem and commit again.

## 0.4.0 (2026-12-15)

- **Commit messages with Copilot.** A sparkle button in the commit box writes the message from the staged changes. Git Atlas lists what it will send before each request, with its size: the staged diff and the subjects of your last 12 commits. Lock files, minified files, source maps, `.env` files, keys, certificates and credential files are never sent, only their names. Large diffs are cut to fit the model. With Amend ticked it describes the whole commit. The text goes in as typing would, so Cmd/Ctrl+Z brings back what was there. New settings `gitAtlas.commitMessage.enabled`, `gitAtlas.commitMessage.confirmBeforeSending` and `gitAtlas.commitMessage.model`, all in a new Copilot group of the settings panel.
- **Undo and reflog.** A Tools button in the toolbar opens Undo last action and Reflog. Undo reads the reflog and takes back the latest move after asking: a commit or an amend with a soft reset, so the changes stay staged; a merge, pull, reset, cherry-pick, revert or finished rebase with a keep reset, which refuses rather than lose local changes; a checkout by switching back. It refuses while a merge, rebase, cherry-pick or revert is in progress. The Reflog dialog lists every move of HEAD, with Restore (put the branch back to an entry) and Branch (keep an entry as a new branch). Commands `Git Atlas: Undo Last Action` and `Git Atlas: Show Reflog`.
- **Branch health.** Tools, then Branch health, lists every local or remote branch against the main branch as Merged, Gone, Stale (90 days) or Local only, with ahead and behind counts, the last commit and its author, oldest first. Filter by status or name, tick branches and delete them together after one question that names them and says when commits would be left behind. The checked out branch, branches in another worktree, `main`, `release/` branches and the compared branch cannot be ticked. A branch that gained commits since the list was read is kept. Remote branches are deleted through VS Code's git extension. Command `Git Atlas: Show Branch Health`.
- The Get Started walkthrough has three new steps with screenshots, and the other screenshots were retaken.

## 0.3.3 (2026-12-15)

- The gear opens a settings panel with every option: switches for remote branches, tags, stashes, Gravatar pictures, the status bar button and the pull and fetch options; number fields for commits per page, the width the branch list folds below and the automatic fetch interval; choices for the branch list, the dates and the table columns. It takes the right column in the editor tab and the whole view in the side bar. Escape closes it, and Reset to defaults asks first.
- New settings `gitAtlas.graph.dates` (relative or absolute dates) and `gitAtlas.graph.columns` (which columns the table shows). Settings changes apply at once, from the panel or from VS Code's settings editor.
- Pull and fetch options in the panel edit the built-in Git settings (`git.fetchOnPull`, `git.autoStash`, `git.pullTags`, `git.autofetch`, `git.autofetchPeriod`), which Source Control shares.
- With several repositories open, "Open with" picks the repository to show at start: the one used last, or one you choose. The last repository you switched to is remembered across restarts.
- Fixed: switching repository and then changing a filter or the branch list put the previous repository back as the remembered one. The page no longer writes the repository, only the host does.
- Tooltips on every button, tab and toggle are now drawn by Git Atlas, because the native tooltip was not showing in the webview. They show after a short pause, and on keyboard focus.
- The branch list fold width is now a preference (default 1000 px) instead of a fixed value. A new Get Started step shows the panel.

## 0.3.2 (2026-12-15)

- Pull no longer fails with "Failed to execute git". It checks for a branch and an upstream first. When both sides have new commits it asks whether to merge or rebase. Any other failure shows the reason from git, such as the files your local changes would overwrite. A push the remote turned down says to pull first.
- A git error now shows the line that says what went wrong, not the first line of output, which for a pull was the fetch progress.
- The refs navigator in the editor tab can be folded into a slim rail with the button in the Branches header, and brought back from the rail. Below 1000 px wide it folds by itself. Once you choose, the choice is kept for the workspace.
- The screenshots moved into a Get Started walkthrough, on the Welcome page or from `Git Atlas: Open Walkthrough`. VS Code does not show images on an extension's details page unless they come from a public https address, so the README no longer carries them.

## 0.3.1 (2026-12-15)

- A Git Atlas button at the left of the status bar opens the graph full screen: an editor tab with both side bars hidden. The same button leaves full screen. Also the command `Git Atlas: Toggle Full Screen`; the setting `gitAtlas.statusBar.enabled` hides the button. The extension now starts when VS Code finishes starting, so the button is there before the view is opened.
- The toolbar fits any width. Labels turn into icons as the panel narrows, and controls that still do not fit move to a second line instead of being cut off.
- The graph table drops the commit hash, the date and the author as the panel narrows, so the column titles no longer overlap and the description keeps its room. The author and date cells show the full name and time in a tooltip.
- Tooltips on every button, tab and toggle.
- The settings button is a gear.

## 0.3.0 (2026-12-15)

- Search the whole history, not only the loaded graph, by message, author, hash, content (commits that added or removed the text) or file. Filters for author, date range, path and branches, case and regular expression toggles, and the matching line under each result. A result older than the loaded graph loads the graph down to it. The command `Git Atlas: Search Commits` opens it. This replaces the find over the loaded rows and ref names; use the branch filter to narrow by branch.
- Merge preview: merging from a menu opens a dialog that says, before anything changes, how many commits come in, which files would conflict, whether your uncommitted changes overlap, and whether staged changes block the merge. It uses `git merge-tree`, so nothing in the repository is touched. Git older than 2.38 still merges, without the preview.
- Compare shows whether merging the compared branch into the base would conflict, and lists the conflicting files first with a red C.
- Release notes: Markdown for the commits between two refs, from a tag or branch menu or from Compare. Group by pull request, author or nothing, choose whether each line shows the hash, the author and the body, preview it, then copy it or open it in an editor.
- A git error that introduces a list of files, such as the files a merge would overwrite, now shows those files in the message.
- Extension icon, gallery banner and screenshots.

## 0.2.0 (2026-12-15)

- Gravatar pictures for commit authors in the graph and the commit details, with initials when an author has none. Only a SHA-256 hash of the email is sent, and the setting `gitAtlas.avatars.gravatar` turns it off immediately.

## 0.1.0 (2026-12-15)

First version.

- Git graph of all local and remote branches, tags and stashes, with the uncommitted changes as the first row.
- Secondary side bar view and an editor tab layout, from the same code.
- Commit details with changed files (list or tree) that open in VS Code's diff editor.
- Working changes: stage, unstage, discard, commit, amend, stash, and continue or abort a stopped merge, rebase, cherry-pick or revert.
- Compare any two refs by tips, since the merge base, or against the working tree.
- Commit and badge context menus: checkout, branch, tag, merge, rebase, cherry-pick, revert, reset, compare, copy, open on the remote.
- Search, branch filters, multi-repository selector and the setting `gitAtlas.graph.pageSize`.
