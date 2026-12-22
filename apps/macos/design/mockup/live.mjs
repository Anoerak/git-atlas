import { ic, avatar } from './desktop.mjs'
import { CHECKS } from './data-prs.mjs'

// One set of presentations per activity: compact leading and trailing, minimal and expanded. The notch draws
// them itself; the system draws the same four when the activity is started with ActivityKit.
export const KINDS = {
  conflict: { color: '#f2777a', icon: 'rebase', name: 'Rebase stopped', lead: ic('rebase'), trail: '<b>2</b>', min: ic('rebase') },
  push: { color: '#4da3ff', icon: 'up', name: 'Pushing', lead: ic('up'), trail: '<b>9/14</b>', min: ic('up') },
  ci: { color: '#e2a53a', icon: 'spinner', name: 'Checks running', lead: ic('spinner'), trail: '<b>2/5</b>', min: ic('spinner') },
  merged: { color: '#a371f7', icon: 'merged', name: 'Merged', lead: ic('merged'), trail: '<b>#418</b>', min: ic('merged') },
  review: { color: '#4da3ff', icon: 'eye', name: 'Review requested', lead: avatar('devon'), trail: '<b>#231</b>', min: avatar('devon') },
}

export const lead = (k) => `<span class="lv-i" style="color:${KINDS[k].color}">${KINDS[k].lead}</span>`
export const trail = (k) => `<span class="lv-t" style="color:${KINDS[k].color}">${KINDS[k].trail}</span>`
export const minimal = (k) => `<span class="lv-i" style="color:${KINDS[k].color}">${KINDS[k].min}</span>`

let CAM = true
const head = (k, right) => `<div class="hd"><div class="fl" style="flex:1;color:${KINDS[k].color}">${KINDS[k].lead}<b style="color:#fff;font-size:13px">${KINDS[k].name}</b></div>${CAM ? '<div class="cam"></div>' : ''}<div class="fl r tx2" style="flex:1;font-size:12px">${right}</div></div>`
const line = (html) => `<div class="stl" style="height:28px;font-size:12.5px;padding:0 10px">${html}</div>`
const dot = '<i></i>'

// cam false: the menu bar presentation of the system, which has no camera housing to leave room for.
export function expanded(k, cam = true) {
  CAM = cam
  if (k === 'conflict') return conflict()
  if (k === 'push') return push()
  return checks()
}

function conflict() {
  const seg = (c) => `<i style="flex:1;height:5px;border-radius:3px;background:${c}"></i>`
  return `${head('conflict', 'Step 2 of 4 ' + dot + ' 4 min ago')}
${line('<b>feature/rate-limiter</b>onto <b>main</b>' + dot + 'stopped at <span class="mono">f05b48d</span> Add Redis-backed token bucket')}
<div style="display:flex;gap:4px;padding:6px 10px 10px">${seg('#81b88b')}${seg('#f2777a')}${seg('rgba(255,255,255,.2)')}${seg('rgba(255,255,255,.2)')}</div>
<div class="lv-tab">
<div class="lv-r"><span class="lv-x">U</span><span>limiter.ts</span><span class="tx3">src/rate-limit/</span><span class="sp"></span><span class="tx2">both modified</span><span class="tx3">2 hunks</span></div>
<div class="lv-r"><span class="lv-x">U</span><span>config.ts</span><span class="tx3">src/</span><span class="sp"></span><span class="tx2">both modified</span><span class="tx3">1 hunk</span></div>
</div>
<div class="lv-btn"><button class="bt pri">${ic('open')}Open in VS Code</button><button class="bt">${ic('graph')}Show in graph</button><button class="bt off">Continue</button><span class="sp"></span><button class="bt dng">Abort rebase</button></div>`
}

function push() {
  return `${head('push', '2 commits')}
${line('<b>feature/rate-limiter</b>to <b>origin</b>' + dot + 'started from Git Atlas')}
<div style="padding:8px 12px 4px"><div style="height:6px;border-radius:3px;background:rgba(255,255,255,.16)"><div style="width:64%;height:6px;border-radius:3px;background:#4da3ff"></div></div>
<div style="display:flex;margin-top:6px;font-size:11.5px" class="tx2"><span>Writing objects 9 of 14</span><span class="sp"></span><span>38 KiB/s</span></div></div>
<div class="lv-tab" style="margin-top:4px">
<div class="lv-r"><span class="mono tx3">3f9a2c1</span><span>Expose rate-limit headers on 429 responses</span></div>
<div class="lv-r"><span class="mono tx3">9be7d04</span><span>Cover limiter edge cases with table-driven tests</span></div>
</div>`
}

function checks() {
  const row = (c) => `<div class="lv-r"><svg class="ic k-${c.st}"><use href="#i-${c.st === 'run' ? 'spinner' : c.st === 'ok' ? 'ok' : 'queued'}"/></svg><span>${c.name}</span><span class="sp"></span><span class="tx3 mono">${c.time || 'queued'}</span></div>`
  return `${head('ci', '#421 ' + dot + ' 2m 10s')}
${line('Add sliding-window rate limiter with per-key quotas' + dot + 'harbor-api')}
<div class="lv-tab">${CHECKS.map(row).join('')}</div>
<div class="lv-btn"><button class="bt pri">${ic('pr')}Open #421</button><button class="bt">${ic('open')}Open on GitHub</button></div>`
}

export const LIVE_CSS = `
.lv-i{display:inline-flex;align-items:center}
.lv-t{font-size:12px;display:inline-flex;align-items:center}
.lv-tab{margin:0 8px}
.lv-r{height:26px;display:flex;align-items:center;gap:8px;padding:0 8px;border-top:1px solid rgba(255,255,255,.08);font-size:12.5px;white-space:nowrap}
.lv-r:first-child{border-top:0}
.lv-x{width:16px;height:16px;border-radius:4px;background:rgba(242,119,106,.22);color:#f2777a;font:700 10px/16px system-ui;text-align:center}
.lv-btn{display:flex;gap:8px;padding:10px 10px 0;align-items:center}
`
