import { mkdirSync, writeFileSync } from 'node:fs'
import { BASE } from './css-base.mjs'
import { GRAPH_CSS } from './graph-rows.mjs'
import { LIVE_CSS } from './live.mjs'
import { OPEN_CSS, graphBoard, changesBoard, prsBoard } from './notch-open.mjs'
import { LIVE_NOTCH_CSS, restBoard, conflictBoard, pushCiBoard } from './notch-live.mjs'
import { BOARDS_B } from './boards-b.mjs'
import { graphTallBoard } from './notch-graph-tall.mjs'
import { SPEC_CSS } from './specs.mjs'
import { placementBoard, PLACEMENT_CSS } from './board-placement.mjs'

const OUT = process.argv[2]
mkdirSync(`${OUT}/project`, { recursive: true })

const STATIC = `class Component extends DCLogic {
  renderVals() {
    return {}
  }
}`

function page({ title, body, css }) {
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
${BASE}${css}
</style>
</helmet>
${body}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":900}}'>
${STATIC}
</script>
</body>
</html>
`
}

const NOTCH_CSS = GRAPH_CSS + LIVE_CSS + OPEN_CSS + LIVE_NOTCH_CSS + SPEC_CSS

// [file, board title, html, css]. The number in front of a title is its place on the canvas, added below.
const ALL = [
  ['Notch-rest.dc.html', 'The notch at rest and while something runs', restBoard(), NOTCH_CSS],
  ['Notch-graph.dc.html', 'Open: Graph', graphBoard(), NOTCH_CSS],
  ['Notch-graph-tall.dc.html', 'Open: Graph, extended from the notch (variant)', graphTallBoard(), NOTCH_CSS],
  ['Notch-changes.dc.html', 'Open: Changes', changesBoard(), NOTCH_CSS],
  ['Notch-prs.dc.html', 'Open: Pull requests', prsBoard(), NOTCH_CSS],
  ['Live-conflict.dc.html', 'Live: rebase stopped on a conflict', conflictBoard(), NOTCH_CSS],
  ['Live-push-ci.dc.html', 'Live: a push, then its checks', pushCiBoard(), NOTCH_CSS],
  ...BOARDS_B(NOTCH_CSS),
  ['Notch-placement.dc.html', 'Where the notch goes: the main display, hardware or drawn', placementBoard(), NOTCH_CSS + PLACEMENT_CSS],
]
const byFile = Object.fromEntries(ALL.map((b) => [b[0], b]))
const plain = (t) => t.replace(/^\d+ · /, '')

// One row of the canvas per theme, in reading order.
const ROWS = [
  ['The notch: at rest and open, one board per tab, and a variant that extends the graph from the camera housing', ['Notch-rest', 'Notch-graph', 'Notch-graph-tall', 'Notch-changes', 'Notch-prs']],
  ['Live Activities in the notch, and what the system draws from the same views', ['Live-conflict', 'Live-push-ci', 'System-live-activity']],
  ['Widgets and notifications', ['Widgets', 'Widgets-accented', 'Notifications']],
  ['The app window, with PR Overview rebuilt, and the settings', ['Window-prs', 'Window-inbox', 'Window-graph', 'Settings']],
  ['Where the notch goes: the main display, hardware or drawn, and the option for it', ['Notch-placement']],
]
const BOARDS = ROWS.flatMap(([, names]) => names.map((n) => byFile[`${n}.dc.html`]))
if (BOARDS.length !== ALL.length || BOARDS.some((b) => !b)) throw new Error('ROWS and the board list disagree')
BOARDS.forEach((b, i) => { b[1] = `${i + 1} · ${plain(b[1])}` })

for (const [file, title, body, css] of BOARDS) {
  const html = page({ title, body, css })
  writeFileSync(`${OUT}/project/${file}`, html)
  console.log(file.padEnd(34), String(html.length).padStart(7), 'chars')
}

const W = 1440, H = 900, GAP = 80
const rowY = (r) => 300 + r * (H + 300)
const boards = {}
const notes = {}
ROWS.forEach(([text, names], r) => {
  names.forEach((n, c) => {
    const file = `${n}.dc.html`
    boards[file] = { x: c * (W + GAP), y: rowY(r), w: W, h: H, title: byFile[file][1] }
  })
  notes[`row${r + 1}`] = { x: 0, y: rowY(r) - 260, text, kind: 'title1', maxW: 4400 }
})

const canvas = {
  v: 3,
  createdOnFiles: { v: 1, at: new Date().toISOString() },
  title: 'Git Atlas for macOS: notch, Live Activities, widgets, notifications and PR Overview',
  launch: { view: 'canvas' },
  pages: [],
  boards,
  order: BOARDS.map(([file]) => file),
  notes,
  designSystems: [],
}
writeFileSync(`${OUT}/project/canvas.json`, JSON.stringify(canvas, null, 2))
console.log('canvas.json written,', BOARDS.length, 'boards')
