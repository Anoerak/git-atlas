import { mkdirSync, writeFileSync } from 'node:fs'
import { css } from './css.mjs'
import { script } from './script.mjs'
import { mainShell, wideShell, sidebarGraph, sidebarChanges, sidebarCompare, wideGraph, contextMenu } from './views.mjs'
import { NEW_CSS } from './css-new.mjs'
import { searchSidebar, searchWide } from './search-views.mjs'
import { compareConflict, compareClean, mergeDialog } from './merge-views.mjs'
import { notesDialog } from './notes-views.mjs'
import { settingsWide, settingsSidebar, SETTINGS_CSS } from './settings-views.mjs'
import { TREE_CSS } from './tree-css.mjs'
import * as tree from './tree-views.mjs'
import * as rebase from './rebase-views.mjs'
import { REBASE_CSS } from './rebase-css.mjs'
import { PR_CSS } from './pr-css.mjs'
import * as pr from './pr-views.mjs'
import * as prp from './pr-page-views.mjs'
import { PAGE_CSS } from './pr-page-css.mjs'
import { INBOX_CSS, LINK_CSS, PRSET_CSS } from './pr-css.mjs'
import { graphLinkBoard } from './pr-link-view.mjs'
import { prSettingsBoard } from './pr-settings-view.mjs'
import * as pri from './pr-inbox-views.mjs'

const OUT = process.argv[2]
mkdirSync(`${OUT}/project`, { recursive: true })

const STATIC = `class Component extends DCLogic {
  renderVals() {
    return {}
  }
}`

function page({ title, theme, body, js, extraCss = '' }) {
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>${title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<style>
${css(theme)}${extraCss}
</style>
</helmet>
${body}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":900}}'>
${js}
</script>
</body>
</html>
`
}

const sideRows = '.row{height:44px}\n.rows{padding-top:2px}\n'
const wideRowsCss = '.row{height:28px}\n.row .rt{padding-left:0}\n.row .bg{height:17px}\n'

const treeCss = wideRowsCss + NEW_CSS + TREE_CSS
const treePage = (title, body) => page({ title, theme: 'dark', body, js: STATIC, extraCss: treeCss })
const rebasePage = (title, body) => page({ title, theme: 'dark', body, js: STATIC, extraCss: treeCss + REBASE_CSS })

const prCss = wideRowsCss + NEW_CSS + PR_CSS
const prPage = (title, body, extra = '') => page({ title, theme: 'dark', body, js: STATIC, extraCss: prCss + extra })

const files = {
  'Main.dc.html': page({ title: 'Git Atlas in the secondary side bar', theme: 'dark', body: mainShell('dark', sidebarGraph()), js: script({ H: 44, wide: false, sel: 'r5', theme: 'dark' }), extraCss: sideRows }),
  'Sidebar-changes.dc.html': page({ title: 'Working changes in the side bar', theme: 'dark', body: mainShell('dark', sidebarChanges()), js: STATIC }),
  'Sidebar-compare.dc.html': page({ title: 'Branch comparison in the side bar', theme: 'dark', body: mainShell('dark', sidebarCompare()), js: STATIC }),
  'Editor-graph.dc.html': page({ title: 'Full graph in an editor tab', theme: 'dark', body: wideShell(wideGraph()), js: script({ H: 28, wide: true, sel: 'r5', theme: 'dark' }), extraCss: wideRowsCss }),
  'Editor-context-menu.dc.html': page({ title: 'Commit context menu', theme: 'dark', body: wideShell(wideGraph(contextMenu())), js: script({ H: 28, wide: true, sel: 'mg', theme: 'dark' }), extraCss: wideRowsCss }),
  'Sidebar-light.dc.html': page({ title: 'Light theme in the side bar', theme: 'light', body: mainShell('light', sidebarGraph()), js: script({ H: 44, wide: false, sel: 'r5', theme: 'light' }), extraCss: sideRows }),
  'Search-sidebar.dc.html': page({ title: 'Search the whole history in the side bar', theme: 'dark', body: mainShell('dark', searchSidebar()), js: STATIC, extraCss: NEW_CSS }),
  'Search-editor.dc.html': page({ title: 'Content search with filters in an editor tab', theme: 'dark', body: wideShell(searchWide()), js: STATIC, extraCss: wideRowsCss + NEW_CSS }),
  'Merge-preview-dialog.dc.html': page({ title: 'Merge with a conflict preview', theme: 'dark', body: wideShell(wideGraph(mergeDialog())), js: script({ H: 28, wide: true, sel: 'mg', theme: 'dark' }), extraCss: wideRowsCss + NEW_CSS }),
  'Compare-conflict.dc.html': page({ title: 'Compare with a conflict banner', theme: 'dark', body: mainShell('dark', compareConflict()), js: STATIC, extraCss: NEW_CSS }),
  'Compare-clean.dc.html': page({ title: 'Compare with a clean merge banner', theme: 'dark', body: mainShell('dark', compareClean()), js: STATIC, extraCss: NEW_CSS }),
  'Settings-editor.dc.html': page({ title: 'Settings panel in an editor tab', theme: 'dark', body: wideShell(settingsWide()), js: script({ H: 28, wide: true, sel: 'r5', theme: 'dark' }), extraCss: wideRowsCss + NEW_CSS + SETTINGS_CSS }),
  'Settings-sidebar.dc.html': page({ title: 'Settings panel in the side bar', theme: 'dark', body: mainShell('dark', settingsSidebar()), js: STATIC, extraCss: NEW_CSS + SETTINGS_CSS }),
  'Tree-commit-card.dc.html': treePage('Hover card on a commit', tree.commitCardBoard()),
  'Tree-branch-card.dc.html': treePage('Hover card on a branch', tree.branchCardBoard()),
  'Tree-focus.dc.html': treePage('Focus a branch', tree.focusBoard()),
  'Tree-simplify.dc.html': treePage('Simplify the graph', tree.simplifyBoard()),
  'Tree-context-menu.dc.html': treePage('Right-click with the new entries', tree.menuBoard()),
  'Tree-where.dc.html': treePage('Where did this commit go', tree.whereBoard()),
  'Tree-pick-conflict.dc.html': treePage('Cherry-pick onto a branch: conflict', tree.pickConflictBoard()),
  'Tree-pick-clean.dc.html': treePage('Cherry-pick onto a branch: clean', tree.pickCleanBoard()),
  'Tree-drag.dc.html': treePage('Drag a branch to move it', tree.dragBoard()),
  'Tree-move-dialog.dc.html': treePage('Confirm moving a branch', tree.moveBoard()),
  'Tree-pinned.dc.html': treePage('Pinned commits', tree.pinnedBoard()),
  'Rebase-menu.dc.html': rebasePage('Interactive rebase: the entry', rebase.menuBoard()),
  'Rebase-start.dc.html': rebasePage('Interactive rebase: choose what happens to each commit', rebase.startBoard()),
  'Rebase-edit.dc.html': rebasePage('Interactive rebase: squash and reword', rebase.editBoard()),
  'Rebase-drag.dc.html': rebasePage('Interactive rebase: drag to reorder', rebase.dragBoard()),
  'Rebase-confirm.dc.html': rebasePage('Interactive rebase: confirm and start', rebase.confirmBoard()),
  'Rebase-progress.dc.html': page({ title: 'Rebase in progress in the side bar', theme: 'dark', body: mainShell('dark', rebase.progressSidebar()), js: STATIC, extraCss: treeCss + REBASE_CSS }),
  'Prs-sidebar.dc.html': page({ title: 'Pull requests in the side bar', theme: 'dark', body: mainShell('dark', pr.prsSidebar()), js: STATIC, extraCss: prCss }),
  'Prs-editor.dc.html': prPage('Pull requests in an editor tab', pr.prWide()),
  'Prs-menu.dc.html': prPage('Right-click a pull request', pr.prMenuBoard()),
  'Pr-conversation.dc.html': prPage('One pull request: conversation', prp.conversationBoard(), PAGE_CSS),
  'Pr-files.dc.html': prPage('One pull request: files and a diff', prp.filesBoard(), PAGE_CSS),
  'Inbox-sidebar.dc.html': page({ title: 'Inbox in the side bar', theme: 'dark', body: mainShell('dark', pri.inboxSidebar()), js: STATIC, extraCss: prCss + INBOX_CSS }),
  'Inbox-editor.dc.html': prPage('Inbox in an editor tab', pri.inboxWide(), INBOX_CSS),
  'Pr-graph.dc.html': prPage('Show in graph from a pull request', graphLinkBoard(), TREE_CSS + LINK_CSS),
  'Pr-settings.dc.html': prPage('Pull request settings and the PR Overview notice', prSettingsBoard(), SETTINGS_CSS + PRSET_CSS),
  'Release-notes.dc.html': page({ title: 'Release notes as Markdown', theme: 'dark', body: wideShell(wideGraph(notesDialog())), js: script({ H: 28, wide: true, sel: 'mg', theme: 'dark' }), extraCss: wideRowsCss + NEW_CSS }),
}

for (const [name, html] of Object.entries(files)) {
  writeFileSync(`${OUT}/project/${name}`, html)
  console.log(name.padEnd(30), String(html.length).padStart(7), 'chars')
}

const W = 1440, H = 900, GAP = 80
const col = (i) => i * (W + GAP)
const ROW1 = 300, ROW2 = ROW1 + H + 300, ROW3 = ROW2 + H + 300, ROW4 = ROW3 + H + 300, ROW5 = ROW4 + H + 300
const ROW6 = ROW5 + H + 300, ROW7 = ROW6 + H + 300, ROW8 = ROW7 + H + 300, ROW9 = ROW8 + H + 300, ROW10 = ROW9 + H + 300, ROW11 = ROW10 + H + 300
const board = (x, y, title, interactive) => ({ x, y, w: W, h: H, title, ...(interactive ? { is_interactive: true } : {}) })
const R12 = ROW11 + H + 300, R13 = R12 + H + 300, R14 = R13 + H + 300
const canvas = {
  v: 3,
  createdOnFiles: { v: 1, at: new Date().toISOString() },
  title: 'Git Atlas: VS Code git graph mock-up',
  launch: { view: 'canvas' },
  pages: [],
  boards: {
    'Main.dc.html': board(col(0), ROW1, '1 · Graph in the secondary side bar', true),
    'Sidebar-changes.dc.html': board(col(1), ROW1, '2 · Working changes and commit', false),
    'Sidebar-compare.dc.html': board(col(2), ROW1, '3 · Compare two branches', false),
    'Editor-graph.dc.html': board(col(0), ROW2, '4 · Full graph in an editor tab', true),
    'Editor-context-menu.dc.html': board(col(1), ROW2, '5 · Right-click on a commit', false),
    'Sidebar-light.dc.html': board(col(2), ROW2, '6 · Light theme', true),
    'Search-sidebar.dc.html': board(col(0), ROW3, '7 · Search the whole history', false),
    'Search-editor.dc.html': board(col(1), ROW3, '8 · Content search with filters', false),
    'Merge-preview-dialog.dc.html': board(col(2), ROW3, '9 · Merge with a conflict preview', false),
    'Compare-conflict.dc.html': board(col(0), ROW4, '10 · Compare: would conflict', false),
    'Compare-clean.dc.html': board(col(1), ROW4, '11 · Compare: merges cleanly', false),
    'Release-notes.dc.html': board(col(2), ROW4, '12 · Release notes as Markdown', false),
    'Settings-editor.dc.html': board(col(0), ROW5, '13 · Settings panel in an editor tab', false),
    'Settings-sidebar.dc.html': board(col(1), ROW5, '14 · Settings panel in the side bar', false),
    'Tree-commit-card.dc.html': board(col(0), ROW6, '15 · Hover card on a commit', false),
    'Tree-branch-card.dc.html': board(col(1), ROW6, '16 · Hover card on a branch', false),
    'Tree-focus.dc.html': board(col(2), ROW6, '17 · Focus a branch', false),
    'Tree-simplify.dc.html': board(col(0), ROW7, '18 · Simplify the graph', false),
    'Tree-context-menu.dc.html': board(col(1), ROW7, '19 · Right-click: four new entries', false),
    'Tree-where.dc.html': board(col(2), ROW7, '20 · Where did this go?', false),
    'Tree-pick-conflict.dc.html': board(col(0), ROW8, '21 · Cherry-pick onto a branch: conflict', false),
    'Tree-pick-clean.dc.html': board(col(1), ROW8, '22 · Cherry-pick onto a branch: clean', false),
    'Tree-drag.dc.html': board(col(2), ROW8, '23 · Drag a branch to move it', false),
    'Tree-move-dialog.dc.html': board(col(0), ROW9, '24 · Confirm the move', false),
    'Tree-pinned.dc.html': board(col(1), ROW9, '25 · Pinned commits', false),
    'Rebase-menu.dc.html': board(col(0), ROW10, '26 · Interactive rebase: the entry', false),
    'Rebase-start.dc.html': board(col(1), ROW10, '27 · Choose what happens to each commit', false),
    'Rebase-edit.dc.html': board(col(2), ROW10, '28 · Squash and reword', false),
    'Rebase-drag.dc.html': board(col(0), ROW11, '29 · Drag to reorder, with a conflict check', false),
    'Rebase-confirm.dc.html': board(col(1), ROW11, '30 · Confirm and start', false),
    'Rebase-progress.dc.html': board(col(2), ROW11, '31 · While the rebase is stopped', false),
    'Prs-sidebar.dc.html': board(col(0), R12, '32 · Pull requests in the side bar', false),
    'Prs-editor.dc.html': board(col(1), R12, '33 · Pull requests in an editor tab', false),
    'Pr-conversation.dc.html': board(col(2), R12, '34 · One pull request: conversation', false),
    'Pr-files.dc.html': board(col(0), R13, '35 · One pull request: files and a diff', false),
    'Inbox-sidebar.dc.html': board(col(1), R13, '36 · Inbox in the side bar', false),
    'Inbox-editor.dc.html': board(col(2), R13, '37 · Inbox in an editor tab', false),
    'Prs-menu.dc.html': board(col(0), R14, '38 · Right-click a pull request', false),
    'Pr-graph.dc.html': board(col(1), R14, '39 · Show in graph from a pull request', false),
    'Pr-settings.dc.html': board(col(2), R14, '40 · Settings, and the PR Overview notice', false),
  },
  order: ['Main.dc.html', 'Sidebar-changes.dc.html', 'Sidebar-compare.dc.html', 'Editor-graph.dc.html', 'Editor-context-menu.dc.html', 'Sidebar-light.dc.html', 'Search-sidebar.dc.html', 'Search-editor.dc.html', 'Merge-preview-dialog.dc.html', 'Compare-conflict.dc.html', 'Compare-clean.dc.html', 'Release-notes.dc.html', 'Settings-editor.dc.html', 'Settings-sidebar.dc.html', 'Tree-commit-card.dc.html', 'Tree-branch-card.dc.html', 'Tree-focus.dc.html', 'Tree-simplify.dc.html', 'Tree-context-menu.dc.html', 'Tree-where.dc.html', 'Tree-pick-conflict.dc.html', 'Tree-pick-clean.dc.html', 'Tree-drag.dc.html', 'Tree-move-dialog.dc.html', 'Tree-pinned.dc.html', 'Rebase-menu.dc.html', 'Rebase-start.dc.html', 'Rebase-edit.dc.html', 'Rebase-drag.dc.html', 'Rebase-confirm.dc.html', 'Rebase-progress.dc.html', 'Prs-sidebar.dc.html', 'Prs-editor.dc.html', 'Pr-conversation.dc.html', 'Pr-files.dc.html', 'Inbox-sidebar.dc.html', 'Inbox-editor.dc.html', 'Prs-menu.dc.html', 'Pr-graph.dc.html', 'Pr-settings.dc.html'],
  notes: {
    row1: { x: 0, y: 0, text: 'Git Atlas: in the secondary side bar, next to Copilot Chat and GitLens', kind: 'title1', maxW: 4400 },
    row2: { x: 0, y: ROW2 - 260, text: 'The same view as a full editor tab, plus the context menu and the light theme', kind: 'title1', maxW: 4400 },
    row3: { x: 0, y: ROW3 - 260, text: 'New in 0.3: search the whole history, and see a merge before you make it', kind: 'title1', maxW: 4400 },
    row5: { x: 0, y: ROW5 - 260, text: 'Next: the gear opens a settings panel with a switch or a field for every option. Rows tagged new do not exist yet; the rest are real settings', kind: 'title1', maxW: 4400 },
    row6: { x: 0, y: ROW6 - 260, text: 'Next: a richer tree. What you see when you hover a commit or a branch, and a branch lit up on its own', kind: 'title1', maxW: 4400 },
    row7: { x: 0, y: ROW7 - 260, text: 'Fewer rows to read, and four new entries in the right-click menu', kind: 'title1', maxW: 4400 },
    row8: { x: 0, y: ROW8 - 260, text: 'Put a commit on another branch without checking it out, and move a branch by dragging it', kind: 'title1', maxW: 4400 },
    row9: { x: 0, y: ROW9 - 260, text: 'The confirmation after a drag, and a shelf of pinned commits', kind: 'title1', maxW: 4400 },
    row10: { x: 0, y: ROW10 - 260, text: 'Last: an interactive rebase editor. Squash, reword, drop and reorder, with the conflicts checked on a copy before anything changes', kind: 'title1', maxW: 4400 },
    row11: { x: 0, y: ROW11 - 260, text: 'Reordering with a live check, the confirmation with the force push notice, and the rebase when it stops on a conflict', kind: 'title1', maxW: 4400 },
    row12: { x: 0, y: R12 - 260, text: 'Pull requests and the inbox inside Git Atlas, one extension instead of two: two new tabs next to Git, in the side bar and in the editor tab', kind: 'title1', maxW: 4400 },
    row13: { x: 0, y: R13 - 260, text: 'A pull request page with its diff and review threads, and the GitHub inbox with Done and Mute', kind: 'title1', maxW: 4400 },
    row14: { x: 0, y: R14 - 260, text: 'Right-click a pull request, jump to its branch in the graph, and the settings that replace PR Overview', kind: 'title1', maxW: 4400 },
    row4: { x: 0, y: ROW4 - 260, text: 'Merge preview inside Compare, and release notes from any two refs', kind: 'title1', maxW: 4400 },
  },
  designSystems: [],
}
writeFileSync(`${OUT}/project/canvas.json`, JSON.stringify(canvas, null, 2))
console.log('canvas.json written')
