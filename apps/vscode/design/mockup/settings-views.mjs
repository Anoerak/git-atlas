import { secHeader } from './chrome.mjs'
import { ic } from './icons.mjs'
import { btn, wideGraph } from './views.mjs'

// The branch list collapsed to its rail: one button and a vertical label.
const navRail = () => `<div class="rail">${ic('sidebar')}<span>Branches</span></div>`

// One control per kind of option: a switch for on/off, a field for a number, segments for a choice.
const sw = (on) => `<span class="sw${on ? ' on' : ''}" role="switch" aria-checked="${on}"></span>`
const num = (value, unit = '') => `<span class="ni"><button aria-label="Less">−</button><b>${value}</b>${unit ? `<i>${unit}</i>` : ''}<button aria-label="More">+</button></span>`
const seg = (options, current) => `<div class="seg">${options.map((option) => `<button class="${option === current ? 'on' : ''}">${option}</button>`).join('')}</div>`
const chips = (items) => `<div class="st-chips">${items.map(([label, on]) => `<button class="sel" aria-pressed="${on}">${label}${on ? ic('check') : ''}</button>`).join('')}</div>`

// A proposal that does not exist in the extension yet.
const NEW = '<span class="st-new">new</span>'
const row = ({ label, hint = '', control, fresh = false, off = false, stack = false }) =>
  `<div class="st-r${off ? ' off' : ''}${stack ? ' stack' : ''}"><div class="l">${label}${fresh ? NEW : ''}${hint ? `<small>${hint}</small>` : ''}</div>${control}</div>`
const section = (title, scope, rows) => `<div class="st-s">${title}<span>${scope}</span></div>${rows.join('')}`
const links = (items) => `<div class="st-links">${items.map((label) => `<button>${label}</button>`).join('')}</div>`

function sections(wide) {
  return [
    section('View', 'saved for this workspace', [
      row({ label: 'Remote branches', control: sw(true) }),
      row({ label: 'Tags', control: sw(true) }),
      row({ label: 'Stashes', control: sw(true) }),
      ...(wide ? [
        row({ label: 'Branch list', control: seg(['Auto', 'Shown', 'Hidden'], 'Hidden') }),
        row({ label: 'Fold when narrower than', hint: 'Used when the branch list is Auto', control: num('1000', 'px'), fresh: true, off: true }),
      ] : []),
    ]),
    section('Graph', 'all workspaces', [
      row({ label: 'Commits per page', hint: '50 to 5000', control: num('500') }),
      row({ label: 'Dates', control: seg(['Relative', 'Absolute'], 'Relative'), fresh: true }),
      ...(wide ? [row({ label: 'Table columns', control: chips([['Author', true], ['Date', true], ['Commit', true]]), fresh: true, stack: true })] : []),
      row({ label: 'Gravatar pictures', hint: 'Sends a hash of each author’s email to Gravatar. Initials when off.', control: sw(true) }),
    ]),
    section('Pull and fetch', 'shared with Source Control', [
      row({ label: 'Fetch before pull', control: sw(false) }),
      row({ label: 'Stash changes before pull', control: sw(false) }),
      row({ label: 'Pull tags', control: sw(true) }),
      row({ label: 'Fetch automatically', control: sw(false) }),
      row({ label: 'Fetch every', control: num('180', 's'), off: true }),
    ]),
    section('Window', 'all workspaces', [row({ label: 'Status bar button', control: sw(true) })]),
  ].join('')
}

const panel = (wide) => `<div class="st-p">
<div class="st-h">Settings<span class="sp"></span><button class="st-reset">Reset to defaults</button>${btn('x', 'Close settings')}</div>
<div class="st-b">${sections(wide)}</div>
<div class="st-f">${links(wide ? ['Full screen', 'Refresh', 'Select repository…', 'Get started walkthrough', 'All settings in VS Code…'] : ['Open in editor tab', 'Full screen', 'Refresh', 'Select repository…', 'Get started walkthrough', 'All settings in VS Code…'])}</div>
</div>`

// Editor tab: the settings take the right column, so the graph stays visible and reacts as you change things.
export const settingsWide = () => wideGraph('', navRail(), `<div class="dpn">${panel(true)}</div>`)

// Side bar: the settings take the whole view, under the usual header.
export const settingsSidebar = () => `<div class="sec">${secHeader()}<div class="at">${panel(false)}</div></div>`

// Only these two boards show the gear pressed.
export const SETTINGS_CSS = `
.tools>.ib:last-child{background:var(--sel);color:var(--fg);box-shadow:inset 0 0 0 1px var(--selbd)}
.st-p{flex:1;min-height:0;display:flex;flex-direction:column;background:var(--bg)}
.st-h{height:42px;flex:none;display:flex;align-items:center;gap:8px;padding:0 8px 0 14px;border-bottom:1px solid var(--bd);font-weight:600;font-size:13.5px}
.st-h .sp{flex:1}
.st-reset{font-size:12px;font-weight:400;color:var(--acc);padding:0 6px}
.st-b{flex:1;min-height:0;overflow:hidden;padding-bottom:6px}
.st-s{display:flex;align-items:baseline;gap:8px;white-space:nowrap;padding:10px 14px 2px;font-size:10.5px;font-weight:600;letter-spacing:.06em;text-transform:uppercase;color:var(--dim)}
.st-s span{font-weight:400;letter-spacing:0;text-transform:none;font-size:11px}
.st-r{display:flex;align-items:center;gap:12px;min-height:28px;padding:2px 14px;font-size:13px}
.st-r.stack{flex-wrap:wrap;row-gap:4px;padding-bottom:5px}
.st-r.stack .l{flex-basis:100%}
.st-r .l{flex:1;min-width:0}
.st-r small{display:block;margin-top:1px;font-size:11.5px;line-height:1.35;color:var(--mut)}
.st-r.off{opacity:.45}
.st-new{margin-left:7px;padding:0 5px;border:1px solid var(--acc);border-radius:8px;font:600 9.5px/14px system-ui;letter-spacing:.05em;text-transform:uppercase;color:var(--acc);vertical-align:1px}
.sw{position:relative;flex:none;width:30px;height:17px;border-radius:9px;background:var(--ibd)}
.sw::after{content:'';position:absolute;top:2px;left:2px;width:13px;height:13px;border-radius:50%;background:#fff}
.sw.on{background:var(--acc)}
.sw.on::after{left:15px}
.ni{display:inline-flex;align-items:center;flex:none;height:26px;border:1px solid var(--ibd);border-radius:6px;background:var(--inp);font-size:12.5px}
.ni b{min-width:42px;padding:0 6px;font-weight:400;text-align:right;font-variant-numeric:tabular-nums}
.ni i{padding-right:6px;font-style:normal;font-size:11.5px;color:var(--mut)}
.ni button{width:22px;height:100%;font-size:14px;color:var(--mut)}
.ni button:first-child{border-right:1px solid var(--ibd)}
.ni button:last-child{border-left:1px solid var(--ibd)}
.st-chips{display:flex;gap:5px;flex:none}
.st-chips .sel{height:24px;padding:0 8px;font-size:12px}
.st-f{flex:none;padding:6px 10px 10px;border-top:1px solid var(--bd)}
.st-links{display:grid;grid-template-columns:1fr 1fr;gap:2px 8px}
.st-links button{height:26px;padding:0 6px;text-align:left;font-size:12.5px;color:var(--acc);border-radius:5px}
.st-links button:hover{background:var(--hov)}
`
