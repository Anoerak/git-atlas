import { COMMITS, PEOPLE, ago, agoShort, absolute, fileObj } from './data.mjs'
import { layoutGraph, slotPaths } from './layout.mjs'
import { THEMES } from './theme.mjs'

const compact = COMMITS.map((c) => ({
  id: c.id, sha: c.sha, p: c.p, s: c.s, body: c.body, who: PEOPLE[c.who].short, full: PEOPLE[c.who].name, ini: PEOPLE[c.who].ini,
  avc: PEOPLE[c.who].color, ago: ago(c.min), agos: agoShort(c.min), abs: absolute(c.min), refs: c.refs, files: c.files.map(fileObj),
}))

// Classic JS for the artboard: no imports, same layout code as the module.
export function script({ H, wide, sel, theme }) {
  const t = THEMES[theme]
  return `
const PAL = ${JSON.stringify(t.lanes)}
const BG = '${t.bg}', SEL = '${t.sel}', DIM = '${t.dim}', MUT = '${t.mut}'
const H = ${H}, WIDE = ${wide}
const COMMITS = ${JSON.stringify(compact)}
${layoutGraph.toString()}
${slotPaths.toString()}
const alpha = (hex, a) => hex + Math.round(a * 255).toString(16).padStart(2, '0')
const ICON = { head: 'branch', local: 'branch', remote: 'cloud', tag: 'tag', stash: 'stash' }

function badge(ref, col) {
  const kind = ref[0], tint = kind === 'tag' ? PAL[3] : col
  const b = { cls: kind === 'head' ? 'head' : kind === 'stash' ? 'stash' : '', label: ref[1], href: '#i-' + ICON[kind], both: !!ref[2] }
  if (kind === 'head' || kind === 'stash') return Object.assign(b, { fg: kind === 'head' ? '#fff' : MUT, bg: '', bd: '' })
  const soft = kind === 'remote' ? 0.1 : 0.17
  return Object.assign(b, { fg: tint, bg: alpha(tint, soft), bd: alpha(tint, 0.45) })
}

class Component extends DCLogic {
  constructor(props) {
    super(props)
    this.state = { sel: '${sel}', fsel: 0 }
  }
  renderVals() {
    const list = [{ id: 'wip', p: ['r5'], wip: true }].concat(COMMITS)
    const lay = layoutGraph(list, { H: H, LW: 14, PAD: 8, colors: PAL.length })
    const byId = {}
    COMMITS.forEach((c) => (byId[c.id] = c))
    const rows = lay.rows.map((l) => {
      const c = byId[l.id], wip = l.wip, on = this.state.sel === l.id
      const col = wip ? DIM : PAL[l.ci]
      const r = {
        cls: on ? 'sel' : '', pick: () => { if (!wip) this.setState({ sel: l.id, fsel: 0 }) },
        gw: lay.width, h: H, cx: lay.X(l.col), cy: H / 2,
        nr: l.merge ? 4.5 : 5, nf: wip || l.merge ? (on ? SEL : BG) : col, ns: wip || l.merge ? col : 'none', nda: wip ? '2 2' : 'none',
        hr: l.id === 'r5' || on ? 9 : 0, hf: alpha(col, 0.26),
        s: wip ? 'Uncommitted changes' : c.s, sjc: wip ? 'w wn' : '', showAv: !wip,
        who: wip ? '' : c.who, ini: wip ? '' : c.ini, avc: wip ? DIM : c.avc, ago: wip ? '' : WIDE ? c.agos : c.ago, sha: wip ? '' : c.sha,
        meta: wip ? '2 staged · 3 changed · 1 untracked' : '',
        badges: wip ? [] : c.refs.map((x) => badge(x, col)),
      }
      slotPaths(l, PAL, DIM).forEach((x, k) => { r['d' + k] = x.d; r['c' + k] = x.c })
      return r
    })
    const cur = byId[this.state.sel]
    const files = cur.files.map((f, i) => Object.assign({}, f, { cls: i === this.state.fsel ? 'on' : '', dcls: f.st === 'D' ? 'D' : '', pick: () => this.setState({ fsel: i }) }))
    const dirs = []
    files.forEach((f) => {
      let g = dirs.find((x) => x.dir === f.dir)
      if (!g) { g = { dir: f.dir || './', files: [] }; dirs.push(g) }
      g.files.push(f)
    })
    const parent = byId[cur.p[0]]
    const detail = {
      s: cur.s, body: cur.body, hasBody: !!cur.body, who: cur.full, ini: cur.ini, avc: cur.avc, ago: cur.ago, abs: cur.abs, sha: cur.sha,
      parent: parent ? parent.sha : 'none', merge: cur.p.length > 1, parent2: cur.p[1] ? byId[cur.p[1]].sha : '',
      nfiles: files.length, add: files.reduce((a, f) => a + f.add, 0), del: files.reduce((a, f) => a + f.del, 0),
      badges: cur.refs.map((x) => badge(x, PAL[0])),
    }
    return { rows: rows, cur: detail, files: files, groups: dirs, gw: lay.width }
  }
}
`
}
