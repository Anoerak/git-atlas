import { menuBar, scene, board, callout, ic } from './desktop.mjs'

const PANES = [['gear', 'General'], ['window', 'Notch'], ['bell', 'Notifications'], ['user', 'Accounts'], ['folder', 'Repositories'], ['sliders', 'Shortcuts']]

const sw = (on = true) => `<i class="sw${on ? '' : ' off'}"><u></u></i>`
const seg = (items, on) => `<div class="sg">${items.map((t) => `<button class="${t === on ? 'on' : ''}">${t}</button>`).join('')}</div>`
const row = (label, hint, ctl) => `<div class="st-r"><div style="flex:1"><div>${label}</div>${hint ? `<small>${hint}</small>` : ''}</div>${ctl}</div>`
const group = (t, rows) => `<div class="st-g"><h4>${t}</h4><div class="st-c">${rows.join('')}</div></div>`

function settings(x, title, active, body) {
  const side = PANES.map(([i, t]) => `<div class="sb-i${t === active ? ' on' : ''}">${ic(i)}<span>${t}</span></div>`).join('')
  return `<div class="wn" style="left:${x}px;top:56px;width:660px;height:780px"><div class="wn-sb" style="width:170px">${side}</div>
<div class="wn-mn"><div class="wn-tb"><b>${title}</b></div><div class="st-b">${body}</div></div>
<div class="wn-lt"><i style="background:#ff5f57"></i><i style="background:#febc2e"></i><i style="background:#28c840"></i></div></div>`
}

const notchPane = [
  group('The notch', [
    row('Display', 'A hardware notch is extended, never covered', '<span class="tx3">main display</span>'),
    row('If the main display has no notch', 'Drawn 220 pt wide', seg(['Draw one', 'Menu bar item only'], 'Draw one')),
    row('Open', '', seg(['On hover', 'On click'], 'On hover')),
    row('Hover delay', 'Time the pointer rests on the notch', '<span class="mono">300 ms</span><i class="sl"><u></u></i>'),
    row('Repository', 'Following the front window needs Accessibility: off', seg(['Last used', 'Pick for me'], 'Last used')),
  ]),
  group('Live Activities', [
    row('Show activities in', 'Notch draws its own. Menu bar uses the system one.', seg(['Notch', 'Menu bar', 'Both'], 'Notch')),
    row('Rebase, merge or cherry-pick stopped', 'Opens by itself for 4 seconds', sw()),
    row('Push in progress', '', sw()),
    row('Checks running on my pull requests', '', sw()),
    row('Pull request merged', 'Flashes for 6 seconds', sw()),
    row('Review requested', 'Flashes for 6 seconds', sw()),
  ]),
  group('Menu bar item', [
    row('Show Git Atlas in the menu bar', 'The way back into the window', sw()),
    row('While a notch is shown, hide it until something needs me', '', sw(false)),
  ]),
].join('')

const acct = (host, user, how, state, tone) => `<div class="st-r"><div style="flex:1"><div>${host}</div><small>${user} · ${how}</small></div><span class="${tone}" style="display:flex;gap:5px;align-items:center">${state}</span><button class="bt">Sign out</button></div>`

const accounts = [
  group('GitHub accounts', [
    acct('github.com', 'mira-k', 'device flow', `<svg class="ic"><use href="#i-ok"/></svg>Signed in`, 'k-ok'),
    acct('acme.ghe.com', 'mira-k', 'token in the Keychain', `<svg class="ic"><use href="#i-warn"/></svg>SAML not authorised`, 'c-waiting'),
    `<div class="st-r"><button class="bt pri">${ic('plus')}Add account</button><small style="margin-left:6px">Tokens live in the Keychain. The app writes none to a file.</small></div>`,
  ]),
  group('Refresh', [
    row('Pull requests', 'Two minutes, thirty seconds while the notch or the window is open', '<span class="mono">2 min</span><i class="sl"><u></u></i>'),
    row('Notifications', 'GitHub has no push channel for this app, so it polls', '<span class="mono">60 s</span><i class="sl"><u></u></i>'),
    row('Local repositories', 'File changes under .git and the work tree, not a timer', '<span class="tx3">automatic</span>'),
  ]),
  group('Repositories', [
    ...[['harbor-api', '~/Developer/harbor-api', 'github.com'], ['pixel-forge', '~/Developer/pixel-forge', 'github.com'], ['copper-ui', '~/Developer/copper-ui', 'acme.ghe.com'], ['meadow-cli', '~/Developer/meadow-cli', 'github.com']].map(([n, p, h]) => row(n, `${p} · ${h}`, sw())),
    `<div class="st-r"><button class="bt">${ic('folder')}Add folder</button><button class="bt">${ic('search')}Scan ~/Developer</button></div>`,
  ]),
].join('')

export function settingsBoard() {
  const caps = callout(1, '<b>One setting for who draws the activity.</b> Notch is the default; the system version is there for everyone else.', 40, 846, 900, 900)
    + callout(2, '<b>The notch follows the main display</b> and is drawn when there is no hardware one. Menu bar item only turns the drawn notch off. Board 16.', 40, 872, 900, 900)
  return board(scene(900, `${menuBar({ app: 'Git Atlas' })}${settings(30, 'Notch', 'Notch', notchPane)}${settings(710, 'Accounts', 'Accounts', accounts)}${caps}`))
}

export const SETTINGS_CSS = `
.st-b{padding:12px 16px;overflow:hidden;display:flex;flex-direction:column;gap:11px}
.st-g h4{margin:0 0 6px;font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:#6e7681}
.st-c{border:1px solid #2b2b2b;border-radius:8px;background:#232323}
.st-r{display:flex;align-items:center;gap:12px;padding:6px 12px;border-top:1px solid #2b2b2b;min-height:36px}
.st-r:first-child{border-top:0}
.st-r small{display:block;color:#6e7681;font-size:11.5px;line-height:1.3}
.sw{width:30px;height:18px;border-radius:9px;background:#0a84ff;display:block;position:relative;flex:none}
.sw u{position:absolute;right:2px;top:2px;width:14px;height:14px;border-radius:50%;background:#fff}
.sw.off{background:#4a4a4a}
.sw.off u{right:auto;left:2px}
.sl{width:110px;height:4px;border-radius:2px;background:#4a4a4a;display:block;position:relative;flex:none}
.sl u{position:absolute;left:30%;top:-5px;width:14px;height:14px;border-radius:50%;background:#fff}
`
