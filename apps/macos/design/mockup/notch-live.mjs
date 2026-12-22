import { menuBar, notchShape, hwNotch, scene, board, callout, title, NOTCH_W } from './desktop.mjs'
import { KINDS, lead, trail, minimal, expanded } from './live.mjs'
import { specs } from './specs.mjs'

const FL = 64 // compact flank width, in pt

// Compact: the notch grows sideways by one flank each, like the Dynamic Island's compact leading and trailing.
export const compact = (k, cx, opts = {}) => {
  const lw = opts.lw ?? FL
  const tw = opts.tw ?? FL
  const W = NOTCH_W + lw + tw
  const body = `<div class="hd"><div class="fl" style="width:${lw - 9}px;justify-content:center">${opts.lead ?? lead(k)}</div><div class="cam"></div><div class="fl" style="flex:1;justify-content:center">${opts.trail ?? trail(k)}</div></div>`
  return notchShape(W, 38, { er: 6, br: 15, body, flat: true, cx })
}

export const expandedPanel = (k, h) => notchShape(640, h, { er: 9, br: 24, body: expanded(k) })

// A 1.75x strip of the menu bar around the notch, so the small states can be read.
export function zoom(inner, label, text) {
  return `<div class="zc"><div class="zm"><div class="zin"><div class="zbar"></div>${hwNotch(180)}${inner}</div></div><div class="zl"><b>${label}</b><span>${text}</span></div></div>`
}
const mini = (k, opts) => compact(k, 180, opts)

export function restBoard() {
  const real = `${menuBar({ badge: true })}${hwNotch()}${compact('ci', 720)}${callout(1, '1:1 on the 14-inch display: the notch is 220 × 38 pt, each flank adds 64 pt over the menu bar.', 36, 74, 440)}`
  const idle = `<div class="zc"><div class="zm"><div class="zin"><div class="zbar"></div>${hwNotch(180)}</div></div><div class="zl"><b>Idle</b><span>Nothing drawn. The hardware notch stays as it is.</span></div></div>`
  const need = zoom(notchShape(220 + 50, 38, { er: 6, br: 15, flat: true, cx: 180 + 25, body: `<div class="hd"><div class="cam"></div><div class="fl" style="flex:1;justify-content:center"><i style="width:7px;height:7px;border-radius:50%;background:#f2777a;display:block"></i><b style="font-size:12px;margin-left:3px">5</b></div></div>` }), 'Needs you', 'Five things wait: reviews, failing checks, unread. Click opens the pull request tab.')
  const cards = [
    idle, need,
    zoom(mini('ci'), 'Checks running', 'Spinner on the left, finished checks of the total on the right.'),
    zoom(mini('conflict'), 'Stopped on a conflict', 'Red rebase mark and the number of files still in conflict.'),
    zoom(mini('merged'), 'Pull request merged', 'A 6 second flash, then it folds back.'),
    zoom(mini('review'), 'Review requested', 'The author on the left and the pull request number. A 6 second flash.'),
    zoom(notchShape(220 + 2 * 44, 38, { er: 6, br: 15, flat: true, cx: 180, body: `<div class="hd"><div class="fl" style="width:35px;justify-content:center">${minimal('conflict')}</div><div class="cam"></div><div class="fl" style="flex:1;justify-content:center">${minimal('ci')}</div></div>` }), 'Two activities', 'Each one gets a minimal icon, one on each side. The urgent one is on the left.'),
    zoom(notchShape(220 + 128, 38, { er: 6, br: 15, flat: true, cx: 180, body: `<div class="hd"><div class="fl" style="width:55px;justify-content:center;color:#81b88b"><svg class="ic"><use href="#i-ok"/></svg></div><div class="cam"></div><div class="fl" style="flex:1;justify-content:center;color:#81b88b;font-size:12px"><b>Passed</b></div></div>` }), 'Ends', 'The result stays for 20 seconds, then the notch is idle again.'),
  ]
  return board(
    scene(150, real),
    scene(750, `<div class="zg">${cards.join('')}</div>${title('The notch at rest and while something runs', 'Closed states. Idle draws nothing; everything else is a compact activity.', 34).replace('top:34px', 'top:30px')}`, 'background:#0d1016')
  )
}

export function conflictBoard() {
  const a = `${menuBar({ badge: true })}${hwNotch()}${expandedPanel('conflict', 194)}${callout(1, '<b>Opens by itself for 4 seconds</b> when git stops, then folds to the compact form.', 40, 120, 300)}${callout(2, '<b>Continue stays off</b> until no file is in conflict. Abort asks first.', 1120, 150, 290)}`
  const b = `${menuBar({ badge: true })}${hwNotch()}${compact('conflict', 720)}${callout(3, '<b>Compact until it is resolved.</b> It survives a restart of the app, because the state is in .git/rebase-merge.', 40, 76, 360)}${callout(4, '<b>Click</b> opens the Changes tab with the conflicting files first.', 1000, 76, 380)}`
  return board(scene(480, `${a}${title('Rebase stopped on a conflict', 'Expanded when git stops, compact while it waits', 300)}`), scene(420, `${b}${specs(190, [
    ['How it is detected', 'A rebase leaves <code>.git/rebase-merge/</code> with msgnum, end, stopped-sha, head-name and onto (checked on a scratch repository). A merge, cherry-pick and revert leave MERGE_HEAD, CHERRY_PICK_HEAD and REVERT_HEAD, as Git Atlas already reads them.'],
    ['Files in conflict', 'The <code>u</code> entries of <code>git status --porcelain=v2</code>. The number on the flank is how many remain; the activity ends when it reaches zero and the operation finishes.'],
    ['Continue and Abort', 'Continue runs <code>git rebase --continue</code> with the editor turned off, only when no file is unmerged. Abort asks first and says what it throws away.'],
  ])}`))
}

export function pushCiBoard() {
  const a = `${menuBar()}${hwNotch()}${expandedPanel('push', 184)}${callout(1, '<b>Exact for pushes started here.</b> Git prints its progress and the app reads it.', 40, 120, 300)}${callout(2, '<b>Pushes from a terminal or VS Code</b> are detected by their process and show without a percentage.', 1120, 120, 290)}`
  const c = `${menuBar()}${hwNotch()}${expandedPanel('ci', 262)}${callout(3, '<b>Takes over</b> from the push as soon as GitHub reports checks for the branch.', 40, 130, 300)}${callout(4, '<b>Ends with a notification</b> only when a check fails or the last one passes.', 1120, 130, 290)}`
  return board(scene(440, `${a}${title('A push, then the checks it starts', 'Two activities, one after the other', 290)}`), scene(460, `${c}${specs(330, [
    ['Pushes started here', 'The app runs <code>git push --progress</code> and reads the lines git prints on stderr (Writing objects, with count and rate), so the bar is real.'],
    ['Pushes started elsewhere', 'Found in the process list (<code>ps</code> shows same-user git processes). No percentage, only the branch and a moving bar. Best effort: a push that ends between two looks is missed.'],
    ['Checks', 'After a push the branch is polled for check runs every 10 seconds while one is active, every 60 seconds otherwise. These intervals are a plan, to be tuned against the API limit.'],
  ])}`))
}

export const LIVE_NOTCH_CSS = `
.zg{position:absolute;left:36px;top:100px;width:1368px;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:18px 20px}
.zc{background:rgba(0,0,0,.34);border-radius:12px;padding:14px;display:flex;flex-direction:column;gap:10px}
.zm{width:630px;height:69px;overflow:hidden;border-radius:6px;position:relative}
.zin{position:relative;width:360px;height:39.4px;transform:scale(1.75);transform-origin:0 0;background:radial-gradient(500px 300px at 30% 20%,#33445f,#141821)}
.zbar{position:absolute;left:0;right:0;top:0;height:39px;background:rgba(8,8,10,.64)}
.zin .hw{top:0}
.zl{display:flex;flex-direction:column;gap:2px;font-size:13px}
.zl b{color:#fff;font-weight:600}
.zl span{color:rgba(255,255,255,.62);font-size:12.5px}
`
