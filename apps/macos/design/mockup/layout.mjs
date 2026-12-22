// Lane layout: same algorithm the extension would run on the host.
// Input: commits newest first, [{id, p:[parentIds]}]. Output per row: node column and coloured segments.
export function layoutGraph(commits, { H, LW, PAD, colors }) {
  let lanes = [] // {id, ci, dashed}
  let nextCi = 0
  const take = () => nextCi++ % colors
  const free = () => {
    const i = lanes.findIndex((l) => !l)
    return i < 0 ? lanes.length : i
  }
  const X = (i) => PAD + i * LW + LW / 2
  const mid = H / 2
  const rows = []
  let widest = 0

  for (const c of commits) {
    const segs = [] // {ci|'dim', dashed, d}
    const before = lanes.map((l) => (l ? { ...l } : null))
    const incoming = []
    before.forEach((l, i) => l && l.id === c.id && incoming.push(i))
    let col
    if (incoming.length) col = incoming[0]
    else {
      col = free()
      lanes[col] = { id: c.id, ci: c.wip ? 'dim' : take(), dashed: !!c.wip }
    }
    const nodeLane = lanes[col]
    // top half
    before.forEach((l, i) => {
      if (!l) return
      if (incoming.includes(i)) {
        const d = i === col ? `M${X(i)} 0V${mid}` : `M${X(i)} 0C${X(i)} ${mid} ${X(col)} 0 ${X(col)} ${mid}`
        segs.push({ ci: l.ci, dashed: l.dashed, d })
      } else segs.push({ ci: l.ci, dashed: l.dashed, d: `M${X(i)} 0V${H}` })
    })
    // bottom half
    incoming.forEach((i) => i !== col && (lanes[i] = null))
    if (!c.p.length) lanes[col] = null
    else {
      const keep = nodeLane.dashed ? take() : nodeLane.ci
      lanes[col] = { id: c.p[0], ci: keep, dashed: false }
      segs.push({ ci: keep, dashed: false, d: `M${X(col)} ${mid}V${H}` })
      if (nodeLane.dashed) segs[segs.length - 1].dashed = true
      c.p.slice(1).forEach((pid) => {
        let j = lanes.findIndex((l) => l && l.id === pid)
        if (j < 0) {
          j = free()
          lanes[j] = { id: pid, ci: take(), dashed: false }
        }
        segs.push({ ci: lanes[j].ci, dashed: false, d: `M${X(col)} ${mid}C${X(col)} ${H} ${X(j)} ${mid} ${X(j)} ${H}` })
      })
    }
    widest = Math.max(widest, lanes.length, col + 1)
    rows.push({ id: c.id, col, ci: nodeLane.ci, merge: c.p.length > 1, wip: !!c.wip, segs })
  }
  const width = PAD * 2 + widest * LW
  return { rows, width, X }
}

// Group a row's segments into at most `slots` paths by colour, plus one dashed path.
export function slotPaths(row, palette, dim) {
  const by = new Map()
  for (const s of row.segs) {
    const key = s.dashed ? 'dash' : String(s.ci)
    by.set(key, (by.get(key) ?? '') + s.d)
  }
  const out = []
  for (const [key, d] of by) {
    if (key === 'dash') continue
    out.push({ d, c: palette[+key] })
  }
  while (out.length < 6) out.push({ d: '', c: 'none' })
  out.length = 6
  out.push({ d: by.get('dash') ?? '', c: dim })
  return out
}
