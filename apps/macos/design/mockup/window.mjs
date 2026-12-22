import { ic } from './desktop.mjs'

// The app window: Git Atlas' dark tokens (#1f1f1f main, #181818 sidebar) inside a macOS frame.
export const win = ({ x = 50, y = 56, w = 1340, h = 800, title = '', tools = '', side = '', main = '' }) => `<div class="wn" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px">
<div class="wn-sb">${side}</div>
<div class="wn-mn"><div class="wn-tb"><b>${title}</b><span class="sp"></span>${tools}</div>${main}</div>
<div class="wn-lt"><i style="background:#ff5f57"></i><i style="background:#febc2e"></i><i style="background:#28c840"></i></div></div>`

export const sbHead = (t) => `<div class="sb-h">${t}</div>`
export const sbItem = (icon, label, count, on = false, tone = '') => `<div class="sb-i${on ? ' on' : ''}">${ic(icon)}<span>${label}</span><span class="sp"></span>${count !== undefined && count !== '' ? `<em class="${tone}">${count}</em>` : ''}</div>`

export const sbRepos = (on = '') => [['harbor-api', 3], ['pixel-forge', 1], ['copper-ui', 2], ['meadow-cli', '']]
  .map(([n, c]) => sbItem('folder', n, c, n === on)).join('')

export const chip = (label, value = '', on = false) => `<span class="ch${on ? ' on' : ''}">${label}${value ? `<b>${value}</b>` : ''}${ic('chev-d')}</span>`
export const search = (ph) => `<span class="sr">${ic('search')}<span class="tx3">${ph}</span></span>`
export const th = (cols) => `<div class="th">${cols.map(([t, w]) => `<span style="${w ? `width:${w}px` : 'flex:1'}">${t}</span>`).join('')}</div>`

export const WINDOW_CSS = `
.wn{position:absolute;border-radius:12px;overflow:hidden;background:#1f1f1f;display:flex;box-shadow:0 24px 60px rgba(0,0,0,.55),0 0 0 1px rgba(255,255,255,.1);color:#ccc;font-size:12.5px}
.wn-sb{width:216px;flex:none;background:#181818;border-right:1px solid #2b2b2b;padding:48px 8px 8px;display:flex;flex-direction:column;gap:1px}
.wn-mn{flex:1;min-width:0;display:flex;flex-direction:column;position:relative}
.wn-tb{height:44px;flex:none;display:flex;align-items:center;gap:8px;padding:0 12px;border-bottom:1px solid #2b2b2b;background:#232323}
.wn-tb b{font-size:13px;color:#fff;font-weight:600}
.wn-lt{position:absolute;left:16px;top:16px;display:flex;gap:8px}
.wn-lt i{width:12px;height:12px;border-radius:50%;display:block}
.sb-h{font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:#6e7681;padding:12px 8px 4px}
.sb-i{height:26px;display:flex;align-items:center;gap:8px;padding:0 8px;border-radius:6px;color:#ccc}
.sb-i.on{background:#04395e;color:#fff}
.sb-i .ic{width:15px;height:15px;color:#9d9d9d}
.sb-i.on .ic{color:#fff}
.sb-i em{font-style:normal;font-size:10.5px;min-width:17px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:rgba(255,255,255,.12);color:#fff;padding:0 4px}
.sb-i em.w{background:#e2a53a;color:#1a1200}
.sb-i em.r{background:#f2777a;color:#1a0000}
.sb-i em.b{background:#0a84ff}
.ch{height:24px;display:inline-flex;align-items:center;gap:6px;padding:0 8px;border-radius:6px;background:#313131;border:1px solid #3c3c3c;font-size:12px;color:#ccc}
.ch b{color:#fff;font-weight:600}
.ch.on{border-color:#0078d4;background:#04395e}
.ch .ic{width:11px;height:11px;color:#9d9d9d}
.sr{height:24px;width:210px;display:inline-flex;align-items:center;gap:6px;padding:0 8px;border-radius:6px;background:#313131;border:1px solid #3c3c3c;font-size:12px}
.sr .ic{width:13px;height:13px;color:#9d9d9d}
.th{height:26px;display:flex;align-items:center;gap:8px;padding:0 12px;font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:#6e7681;border-bottom:1px solid #2b2b2b}
.tb2{height:26px;display:flex;align-items:center;gap:8px;padding:0 12px;font-size:12px;border-bottom:1px solid #2b2b2b;color:#9d9d9d;white-space:nowrap;overflow:hidden}
.tb2 b{color:#fff;font-weight:600}
.tb2 i{width:3px;height:3px;border-radius:50%;background:rgba(255,255,255,.3);display:block;flex:none}
.rw{height:30px;display:flex;align-items:center;gap:8px;padding:0 12px;white-space:nowrap;position:relative}
.rw.sel{background:#04395e}
.rw.sel:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:#0078d4}
.rw .t{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis}
.gh{height:28px;display:flex;align-items:center;gap:6px;padding:0 12px;font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:#9d9d9d;background:#1b1b1b}
.gh .ic{width:12px;height:12px}
.gh i{font-style:normal;font-size:10.5px;min-width:17px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:rgba(255,255,255,.14);color:#fff;padding:0 4px}
.gh i.w{background:#e2a53a;color:#1a1200}
.ins{width:320px;flex:none;border-left:1px solid #2b2b2b;background:#1b1b1b;padding:14px;display:flex;flex-direction:column;gap:10px;overflow:hidden}
.ins h3{margin:0;font-size:14px;font-weight:600;color:#fff;line-height:1.3}
.ins .kv{display:flex;gap:8px;align-items:center;font-size:12px}
.ins .kv span:first-child{width:76px;flex:none;color:#6e7681}
.ins .sec{font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:#6e7681;margin-top:4px}
`
