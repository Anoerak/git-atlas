import { menuBar, scene, board, title, ic } from './desktop.mjs'
import { spec } from './specs.mjs'
import { wg, branchSmall, needsSmall, checksSmall, conflictSmall, prsMedium, checksMedium, branchMedium, inboxMedium, largeGraph } from './widgets.mjs'

const T = (text, sub) => title(text, sub, 46)

// Board 8: every family in full colour, on the desktop.
export function widgetsBoard() {
  const w = [
    wg('small', 36, 150, branchSmall(), 'full', 'Branch'),
    wg('small', 222, 150, needsSmall(), 'full', 'Needs you'),
    wg('medium', 408, 150, prsMedium(), 'full', 'Pull requests'),
    wg('small', 36, 366, checksSmall(), 'full', 'Checks'),
    wg('small', 222, 366, conflictSmall(), 'full', 'Rebase stopped'),
    wg('medium', 408, 366, checksMedium(), 'full', 'Checks'),
    wg('medium', 36, 582, branchMedium(), 'full', 'Branch'),
    wg('medium', 424, 582, inboxMedium(), 'full', 'Inbox'),
    wg('large', 830, 150, largeGraph(), 'full', 'Graph and pull requests'),
  ].join('')
  const notes = [
    spec(36, 784, 380, 'Each repository is a widget choice', 'The widget asks which repository (an AppIntent with a list of the repositories the app knows). Add it twice for two repositories.'),
    spec(446, 784, 340, 'A click opens the app there', 'A row opens the Pull requests tab, the branch the Changes tab, the graph the Graph tab. Deep links, no extra windows.'),
    spec(830, 584, 364, 'Refresh is slow on purpose', 'The system gives a widget a daily budget of reloads, so the app writes a snapshot and asks for a reload only when something changed. Anything urgent goes to the notch and to notifications.'),
    spec(830, 710, 364, 'Sizes', 'Small, medium and large, drawn at the sizes the desktop uses. Extra large is not planned.'),
  ].join('')
  return board(scene(900, `${menuBar()}${w}${notes}${T('Widgets', 'Desktop and Notification Centre, full colour')}`))
}

// Board 9: the same widgets in the accented rendering, and the optional controls.
export function accentedBoard() {
  const w = [
    wg('small', 36, 150, branchSmall(), 'acc', 'Branch'),
    wg('small', 222, 150, needsSmall(), 'acc', 'Needs you'),
    wg('medium', 408, 150, prsMedium(), 'acc', 'Pull requests'),
    wg('small', 36, 366, checksSmall(), 'acc', 'Checks'),
    wg('small', 222, 366, conflictSmall(), 'acc', 'Rebase stopped'),
    wg('medium', 408, 366, checksMedium(), 'acc', 'Checks'),
    wg('large', 830, 150, largeGraph(), 'acc', 'Graph'),
  ].join('')
  const ctl = `<div class="ctl-p" style="left:36px;top:620px"><div class="ctl-h">Controls <span class="tx3">Control Center and the menu bar</span></div>
<div class="ctl-r"><button class="ctl"><i>${ic('sync')}</i><span><b>Fetch all</b><small>4 repositories</small></span></button><button class="ctl"><i>${ic('pr')}</i><span><b>Pull requests</b><small>3 need you</small></span></button><button class="ctl on"><i>${ic('mute')}</i><span><b>Quiet for 1 hour</b><small>On</small></span></button></div></div>`
  const notes = [
    spec(36, 770, 360, 'The system picks the rendering', 'Apple\'s guidance for the Mac says a small widget there uses the accented rendering, so both looks are designed. Status colours go in that mode, so every state also has its own shape: the pull request icon, the check mark and the cross never rely on colour.'),
    spec(430, 770, 340, 'What gets the accent', 'The one thing that matters in each widget (ahead count, needs you, the progress ring) is marked accentable. The rest is white.'),
    spec(830, 584, 364, 'Controls are optional', 'Three buttons for Control Center and the menu bar: fetch all, open pull requests, quiet for an hour. They come after the widget extension works, not before.'),
  ].join('')
  return board(scene(900, `${menuBar()}${w}${ctl}${notes}${T('Widgets, accented, and controls', 'The same views, drawn with one tint')}`))
}

export const WIDGETS_BOARD_CSS = `
.ctl-p{position:absolute;width:760px;border-radius:20px;padding:14px;background:rgba(34,38,48,.78);box-shadow:inset 0 0 0 1px rgba(255,255,255,.08)}
.ctl-h{font-size:12px;font-weight:600;margin-bottom:10px}
.ctl-h span{font-weight:400;margin-left:8px}
.ctl-r{display:flex;gap:12px}
.ctl{display:flex;align-items:center;gap:10px;height:64px;padding:0 14px;border-radius:16px;background:rgba(255,255,255,.12);width:230px}
.ctl i{width:34px;height:34px;border-radius:50%;background:rgba(255,255,255,.16);display:flex;align-items:center;justify-content:center;flex:none}
.ctl b{display:block;font-size:12.5px;font-weight:600}
.ctl small{color:rgba(255,255,255,.6);font-size:11.5px}
.ctl.on{background:#0a84ff}
.ctl.on small{color:rgba(255,255,255,.85)}
`
