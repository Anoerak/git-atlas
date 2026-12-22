import { COMMITS } from './data.mjs'
import { layoutGraph } from './layout.mjs'

const list = [{ id: 'wip', p: ['r5'], wip: true }, ...COMMITS]
const { rows, width } = layoutGraph(list, { H: 46, LW: 14, PAD: 8, colors: 6 })
console.log('width', width)
for (const r of rows) {
  const cells = Array(6).fill('  ')
  cells[r.col] = r.wip ? '◌ ' : r.merge ? '◎ ' : '● '
  const c = COMMITS.find((x) => x.id === r.id)
  console.log(cells.join(''), 'c' + r.ci, r.id.padEnd(4), (c?.s ?? 'WIP').slice(0, 44), '| segs', r.segs.length)
}
