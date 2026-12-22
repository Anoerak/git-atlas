import { menuBar, scene, board, callout, hwNotch, title } from './desktop.mjs'
import { graphRows } from './graph-rows.mjs'
import { openPanel } from './notch-open.mjs'
import { specs } from './specs.mjs'

// Variant of board 2. The panel is 800 x 600 pt and the first lane lands exactly under the camera housing, so the
// history hangs from the notch. Badges and age sit on the left of the lanes, subjects on the right.
const W = 800
const SPINE = (W - 18) / 2 - 85 // 10 padding + 46 age + 2 gaps of 8 + 13 to the middle of the first lane

export function graphTallBoard() {
  const panel = openPanel('graph', 600, `<div>${graphRows({ count: 16, H: 27, sel: 'r5', spine: SPINE })}</div>`,
    '<b>harbor-api</b><i></i>6 changes<i></i>PR <b>#421</b> <span class="c-waiting">waiting for review</span><i></i><span class="k-running">checks running 3 of 5</span><i></i>fetched 2 min ago',
    '<span class="mono tx3">3f9a2c1</span><span>Expose rate-limit headers on 429 responses</span><span class="sp"></span><span class="tx3">↑↓ move  ·  ⏎ open in window  ·  ⌥ fold back  ·  esc close</span>', W)
  const caps = callout(1, '<b>The first lane is exactly under the camera.</b> The history reads as hanging from the notch: branches on the left of it, subjects on the right.', 36, 150, 270, 270)
    + callout(2, '<b>16 commits instead of 9</b>, and the branch tips are visible next to the lanes they belong to.', 1140, 150, 270, 270)
    + callout(3, '<b>The expanded state of the Graph tab</b>, not a fifth tab. A drag down on the tab bar or the expand button grows it, Esc or a drag up folds it back.', 1140, 290, 270, 270)
  const notes = specs(730, [
    ['What changes', '800 × 600 pt instead of 680 × 380. Same rows and selection, laid out around the lanes: age and branch badges on the left, author initials and the subject on the right.'],
    ['What it costs', 'It covers more of the window behind it, and it is no longer a table: the columns do not line up, so scanning by author or date is harder. That is why it is a variant and not the default.'],
    ['My recommendation', 'Keep the table as the default open state and offer this as the expanded state of the Graph tab. The state is remembered per user, and Esc always folds the panel back.'],
  ])
  return board(scene(900, `${menuBar({ badge: true })}${hwNotch()}${panel}${caps}${title('Open: Graph, extended from the notch', 'A variant of board 2: the lanes centred under the camera housing', 650)}${notes}`))
}
