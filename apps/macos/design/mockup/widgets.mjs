import { ic, stIcon, ciIcon, avatar } from './desktop.mjs'
import { PRS, CHECKS, INBOX } from './data-prs.mjs'
import { graphRows } from './graph-rows.mjs'

// Widget families on macOS (points, close to what the desktop shows; Xcode previews give the exact values):
// small 170 x 170, medium 364 x 170, large 364 x 382.
export const SZ = { small: [170, 170], medium: [364, 170], large: [364, 382] }

const min = (m) => (m < 60 ? m + 'm' : m < 1440 ? Math.round(m / 60) + 'h' : Math.round(m / 1440) + 'd')
const dot = '<i class="wd"></i>'

function ring(done, total, size = 60) {
  const r = size / 2 - 5
  const c = 2 * Math.PI * r
  const d = (c * done) / total
  const m = size / 2
  return `<svg width="${size}" height="${size}" viewBox="0 0 ${size} ${size}" aria-hidden="true" style="flex:none"><circle cx="${m}" cy="${m}" r="${r}" fill="none" stroke="rgba(255,255,255,.16)" stroke-width="5"/><circle class="ac k-running" cx="${m}" cy="${m}" r="${r}" fill="none" stroke="currentColor" stroke-width="5" stroke-linecap="round" stroke-dasharray="${d} ${c - d}" transform="rotate(-90 ${m} ${m})"/><text x="${m}" y="${m + 4.5}" text-anchor="middle" fill="#fff" font-size="13" font-weight="600" font-family="-apple-system,system-ui">${done}/${total}</text></svg>`
}

// A widget shell. mode is 'full' or 'acc' (accented rendering, which the system applies on a Mac small widget).
export function wg(family, x, y, inner, mode = 'full', name = '') {
  const [w, h] = SZ[family]
  const cap = name ? `<div class="wc" style="left:${x}px;top:${y - 22}px"><b>${name}</b>${family}</div>` : ''
  return `${cap}<div class="wg ${mode} ${family}" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px">${inner}</div>`
}

export const branchSmall = () => `<div class="wh">${ic('branch')}harbor-api</div>
<div class="wb">feature/rate-limiter</div>
<div class="wr"><span class="k-passing ac"><b>↑2</b></span><span>6 changes</span></div>
<div class="wf">${stIcon('waiting')}<span class="mono tx3">#421</span>${dot}${ciIcon('running')}<span class="k-running">3/5</span></div>`

export const needsSmall = () => `<div class="wh">${ic('pr')}Needs you</div>
<div class="wn ac">5</div>
<div class="wl"><span>${stIcon('waiting')}3 reviews</span><span>${ciIcon('failing')}1 failing</span><span>${stIcon('changes')}1 changes requested</span></div>
<div class="wf tx3">updated 2 min ago</div>`

export const checksSmall = () => `<div class="wh">${ic('run')}#421 checks</div>
<div style="display:flex;justify-content:center;margin:8px 0 6px;color:#e2a53a">${ring(3, 5, 66)}</div>
<div class="wr" style="justify-content:center"><span>unit tests</span><span class="tx3 mono">2m 10s</span></div>
<div class="wf tx3" style="justify-content:center">harbor-api</div>`

export const conflictSmall = () => `<div class="wh c-changes" style="color:#f2777a">${ic('rebase')}Rebase stopped</div>
<div class="wb">feature/rate-limiter</div>
<div class="wr"><span>step 2 of 4</span></div>
<div class="wl" style="margin-top:4px"><span><b class="lv-x" style="display:inline-block;margin-right:6px">U</b>2 files in conflict</span></div>
<div class="wf" style="color:#7cb4ff">${ic('open')}Open in VS Code</div>`

const row = (p) => `<div class="wp">${stIcon(p.state)}<span class="mono tx3" style="width:32px">#${p.n}</span><span class="wt">${p.title}</span>${avatar(p.who)}<span class="k-${p.ci}" style="width:22px;display:flex;justify-content:center">${ciIcon(p.ci)}</span><span class="tx3" style="width:22px;text-align:right">${min(p.min)}</span></div>`

const line = (html) => `<div class="stl" style="height:22px;padding:0;font-size:11.5px">${html}</div>`
const order = [...PRS.filter((p) => p.sec === 'review'), ...PRS.filter((p) => p.sec === 'mine')]

export const prsMedium = () => `<div class="wh">${ic('pr')}Pull requests<span class="sp"></span><span class="tx3">2 min ago</span></div>
${line('<b>3 need you</b><i></i><span class="k-failing">1 of yours is failing</span>')}
${order.slice(0, 4).map(row).join('')}`

export const checksMedium = () => `<div style="display:flex;gap:14px;align-items:center;height:100%">
<div style="display:flex;flex-direction:column;align-items:center;gap:6px;width:92px;color:#e2a53a">${ring(3, 5, 74)}<span class="tx2" style="font-size:11.5px">2m 10s</span></div>
<div style="flex:1;min-width:0"><div class="wh" style="margin-bottom:2px">${ic('run')}#421 checks</div><div class="tx3" style="font-size:11.5px;margin-bottom:4px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">Add sliding-window rate limiter</div>
${CHECKS.map((c) => `<div class="wp" style="height:20px"><svg class="ic k-${c.st}" style="width:13px;height:13px"><use href="#i-${c.st === 'run' ? 'spinner' : c.st === 'ok' ? 'ok' : 'queued'}"/></svg><span class="wt">${c.name}</span><span class="tx3 mono" style="font-size:11px">${c.time || 'queued'}</span></div>`).join('')}</div></div>`

// A widget has no room for every ref: keep the current branch and drop the other badges.
const headBadgeOnly = (html) => html.replace(/<span class="bgx2"(?![^>]*#0a84ff)[^>]*>.*?<\/span>/g, '')

export const largeGraph = () => `<div class="wh">${ic('graph')}harbor-api<span class="sp"></span><span class="tx3">fetched 2 min ago</span></div>
${line('<b>feature/rate-limiter</b><i></i>6 changes<i></i><b>#421</b> <span class="c-waiting">waiting</span><i></i><span class="k-running">3/5</span>')}
<div style="margin:2px -4px 0">${headBadgeOnly(graphRows({ count: 8, H: 24, sel: 'none' }))}</div>
<div class="wh" style="margin-top:8px">${ic('pr')}Needs you</div>
${order.slice(0, 3).map(row).join('')}`

const stat = (big, small, cls = '') => `<div class="wsb"><b class="${cls}">${big}</b><span>${small}</span></div>`
export const branchMedium = () => `<div class="wh">${ic('branch')}harbor-api<span class="sp"></span><span class="tx3">fetched 2 min ago</span></div>
<div class="wb" style="font-size:16px">feature/rate-limiter</div>
<div style="display:flex;gap:8px;margin-top:4px">${stat('↑2', 'ahead of origin', 'k-passing ac')}${stat('6', '2 staged')}${stat('#421', 'waiting', 'c-waiting')}${stat('3/5', 'checks running', 'k-running')}</div>
<div class="wf tx2" style="white-space:nowrap;overflow:hidden"><span class="mono tx3">3f9a2c1</span>Expose rate-limit headers on 429 responses</div>`

const kindIc = { pr: 'pr', issue: 'warn', ci: 'run', release: 'tag' }
export const inboxMedium = () => `<div class="wh">${ic('inbox')}Inbox<span class="sp"></span><span class="tx3">2 min ago</span></div>
${line('<b>4 unread</b><i></i>1 review requested<i></i><span class="k-failing">1 CI failure</span>')}
${INBOX.slice(0, 4).map((n) => `<div class="wp"><i class="wdot ac"></i><svg class="ic tx2"><use href="#i-${kindIc[n.kind]}"/></svg><span class="tx2" style="width:70px">${n.repo}</span><span class="wt">${n.title}</span><span class="tx3" style="width:22px;text-align:right">${min(n.min)}</span></div>`).join('')}`

export const WIDGET_CSS = `
.wg{position:absolute;border-radius:22px;padding:14px;background:rgba(34,38,48,.78);box-shadow:0 8px 28px rgba(0,0,0,.35),inset 0 0 0 1px rgba(255,255,255,.08);overflow:hidden;font-size:12.5px;color:#fff;display:flex;flex-direction:column;gap:4px}
.wg.acc{background:rgba(128,146,176,.42)}
.wg.acc [class*="c-"],.wg.acc [class*="k-"]{color:#fff !important}
.wg.acc .ac{color:#a8c8ff !important}
.wg.acc .gr svg{filter:grayscale(1) brightness(1.4)}
.wg.acc .av{filter:grayscale(1)}
.wc{position:absolute;font-size:12px;color:rgba(255,255,255,.62)}
.wc b{color:#fff;font-weight:600;margin-right:8px}
.wh{display:flex;align-items:center;gap:6px;font-size:11.5px;font-weight:600;color:rgba(255,255,255,.7);letter-spacing:.01em}
.wh .ic{width:13px;height:13px}
.wb{font-size:15px;font-weight:600;line-height:1.2;margin-top:4px;word-break:break-word}
.wr{display:flex;gap:8px;align-items:center;font-size:12px;color:rgba(255,255,255,.7)}
.wl{display:flex;flex-direction:column;gap:3px;font-size:12px;color:rgba(255,255,255,.78)}
.wl span{display:flex;align-items:center;gap:6px}
.wl .ic{width:13px;height:13px}
.wf{margin-top:auto;display:flex;align-items:center;gap:6px;font-size:11.5px}
.wf .ic{width:13px;height:13px}
.wn{font-size:38px;font-weight:600;line-height:1.05;margin:2px 0 2px}
.wd{width:3px;height:3px;border-radius:50%;background:rgba(255,255,255,.3);display:block}
.wp{height:25px;display:flex;align-items:center;gap:8px;font-size:12px;white-space:nowrap}
.wp .ic{width:14px;height:14px}
.wt{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis}
.wg .gr{font-size:12px}
.wsb{flex:1;background:rgba(255,255,255,.07);border-radius:10px;padding:6px 8px;display:flex;flex-direction:column}
.wsb b{font-size:17px;font-weight:600}
.wsb span{font-size:10.5px;color:rgba(255,255,255,.6)}
.wdot{width:7px;height:7px;border-radius:50%;background:#0a84ff;display:block;flex:none}
`
