import { ic, SPRITE } from './icons.mjs'

const actItem = (icon, on, badge) => `<span class="act-i${on ? ' on' : ''}">${ic(icon)}${badge ? `<em>${badge}</em>` : ''}</span>`

export function titleBar(title, secOpen) {
  return `<div class="tb"><span class="dots"><i style="background:#ff5f57"></i><i style="background:#febc2e"></i><i style="background:#28c840"></i></span><span class="tb-t">${title}</span><span class="tb-r"><span>${ic('lay-side')}</span><span>${ic('lay-panel')}</span><span class="${secOpen ? 'on' : ''}">${ic('lay-sec')}</span></span></div>`
}

export const activityBar = () => `<div class="act">${actItem('files')}${actItem('search')}${actItem('branch', false, 6)}${actItem('run')}${actItem('ext')}${actItem('pr', false, 3)}<span class="act-sp"></span>${actItem('user')}${actItem('gear')}</div>`

export function tabBar(tabs) {
  return `<div class="tabs">${tabs.map((t) => `<span class="tab${t.on ? ' on' : ''}">${ic(t.icon)}${t.label}${t.sub ? ` <small>${t.sub}</small>` : ''}</span>`).join('')}</div>`
}

export function statusBar({ atlas }) {
  return `<div class="sb"><span class="hi">${ic('branch')}feature/rate-limiter</span><span>${ic('sync')}2↑ 0↓</span><span>${ic('x')}0</span><span>⚠ 1</span><span class="gap"></span>${atlas ? `<span>${ic('atlas')}Atlas: fetched 2 min ago</span>` : ''}<span>Ln 28, Col 3</span><span>Spaces: 2</span><span>UTF-8</span><span>LF</span><span>{ } TypeScript</span></div>`
}

// Secondary side bar header: the three view containers next to each other.
export function secHeader() {
  return `<div class="sec-t"><span class="sec-b">${ic('sparkle')}</span><span class="sec-b">${ic('lens')}</span><span class="sec-b on">${ic('atlas')}</span><span class="sec-n">Git Atlas</span><span class="sec-g"></span><span class="ib">${ic('dots')}</span><span class="ib">${ic('x')}</span></div>`
}

export function windowShell({ title, secOpen, tabs, editor, secondary, atlasStatus = true }) {
  return `${SPRITE}
<div class="win">
${titleBar(title, secOpen)}
<div class="main">${activityBar()}<div class="ed">${tabBar(tabs)}${editor}</div>${secondary ?? ''}</div>
${statusBar({ atlas: atlasStatus })}
</div>`
}
