import { ic } from './icons.mjs'
import { btn } from './views.mjs'
import { REPOS } from './pr-data.mjs'
import { prShell, prNav, wideBar, wideTable } from './pr-views.mjs'

// Same controls as the settings panel of board 13.
const sw = (on) => `<span class="sw${on ? ' on' : ''}" role="switch" aria-checked="${on}"></span>`
const num = (value, unit = '') => `<span class="ni"><button aria-label="Less">−</button><b>${value}</b>${unit ? `<i>${unit}</i>` : ''}<button aria-label="More">+</button></span>`
const seg = (options, current) => `<div class="seg">${options.map((o) => `<button class="${o === current ? 'on' : ''}">${o}</button>`).join('')}</div>`
const chips = (items) => `<div class="st-chips">${items.map(([label, on]) => `<button class="sel" aria-pressed="${on}">${label}${on ? ic('check') : ''}</button>`).join('')}</div>`
const tags = (items) => `<div class="st-tags">${items.map((t) => `<span class="st-tag">${t}${ic('x')}</span>`).join('')}<span class="st-tag add">${ic('plus')}Add</span></div>`
const row = ({ label, hint = '', control, off = false, stack = false }) => `<div class="st-r${off ? ' off' : ''}${stack ? ' stack' : ''}"><div class="l">${label}${hint ? `<small>${hint}</small>` : ''}</div>${control}</div>`
const section = (title, scope, rows) => `<div class="st-s">${title}<span>${scope}</span></div>${rows.join('')}`

const banner = `<div class="st-ban"><div class="st-ban-h">${ic('warn')}PR Overview is also installed</div>
<p>Git Atlas now shows the same pull requests and notifications. With both on, you get two badges, two bells and every toast twice.</p>
<div class="st-ban-a"><button class="sel">Import its settings</button><button class="sel">How to remove it</button></div></div>`

const body = [
  section('Pull requests', 'all workspaces', [
    row({ label: 'Repositories from open folders', hint: 'Reads each folder’s git remotes', control: sw(true) }),
    row({ label: 'Include every remote', hint: 'Off: only the first GitHub remote of a folder', control: sw(false) }),
    row({ label: 'Also watch', control: tags(REPOS.slice(0, 3).map(([r]) => `lumen-labs/${r}`)), stack: true }),
    row({ label: 'GitHub host', hint: 'Auto uses github-enterprise.uri when it is set', control: seg(['Auto', 'github.com', 'Custom'], 'Auto'), stack: true }),
    row({ label: 'Refresh every', control: num('5', 'min') }),
    row({ label: 'Mark as stale after', control: num('14', 'days') }),
    row({ label: 'Show the author', control: sw(true) }),
    row({ label: 'Ignore bots', control: sw(true) }),
    row({ label: 'Sections', control: chips([['Review', true], ['Mine', true], ['Waiting', true], ['Drafts', true]]), stack: true }),
  ]),
  section('Inbox', 'all workspaces', [row({ label: 'Show the inbox', hint: 'GitHub notifications, as on the web', control: sw(true) })]),
  section('Alerts', 'all workspaces', [
    row({ label: 'Count in the status bar', control: sw(true) }),
    row({ label: 'Toasts for new things', hint: 'Off by default. First run stays silent.', control: sw(true) }),
    row({ label: 'Toast for', control: chips([['Review requested', true], ['Checks failing', true], ['Changes requested', true], ['Unread', false]]), stack: true }),
  ]),
].join('')

const panel = `<div class="st-p"><div class="st-h">Settings<span class="sp"></span><button class="st-reset">Reset to defaults</button>${btn('x', 'Close settings')}</div>
${banner}<div class="st-b">${body}</div>
<div class="st-f"><div class="st-links">${['Sign in again', 'Refresh', 'Show output', 'All settings in VS Code…'].map((l) => `<button>${l}</button>`).join('')}</div></div></div>`

// 40: the Pull requests settings, with the notice about the old extension
export const prSettingsBoard = () => prShell(`<div class="at pr-gear-on">${wideBar}<div class="body">${prNav()}${wideTable()}<div class="dpn" style="width:400px">${panel}</div></div></div>`)
