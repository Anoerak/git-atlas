// Dark Modern and Light Modern values for the parts of the window the mock-up draws.
export const THEMES = {
  dark: {
    bg: '#1f1f1f', side: '#181818', bd: '#2b2b2b', fg: '#cccccc', mut: '#9d9d9d', dim: '#6e7681', acc: '#0078d4',
    hov: '#2a2d2e', sel: '#04395e', selbd: '#0078d4', inp: '#313131', ibd: '#3c3c3c', btn: '#0078d4', btnh: '#026ec1',
    add: '#81b88b', del: '#e2736b', mod: '#e2c08d', unt: '#73c991', addbg: 'rgba(46,160,67,.18)', delbg: 'rgba(248,81,73,.17)',
    addbg2: 'rgba(46,160,67,.32)', delbg2: 'rgba(248,81,73,.32)', emp: 'rgba(255,255,255,.035)', ln: '#6e7681', shadow: 'rgba(0,0,0,.55)',
    menu: '#202020', menubd: '#454545', menuhov: '#0078d4', lanes: ['#4da3ff', '#c586c0', '#4ec9b0', '#e2a53a', '#f2777a', '#9ccc65'],
    code: { kw: '#569cd6', ctl: '#c586c0', str: '#ce9178', fn: '#dcdcaa', ty: '#4ec9b0', cm: '#6a9955', num: '#b5cea8', va: '#9cdcfe', cn: '#4fc1ff' },
  },
  light: {
    bg: '#ffffff', side: '#f8f8f8', bd: '#e5e5e5', fg: '#3b3b3b', mut: '#6b6b6b', dim: '#8a8a8a', acc: '#005fb8',
    hov: '#f0f0f0', sel: '#dfeaf7', selbd: '#005fb8', inp: '#ffffff', ibd: '#cecece', btn: '#005fb8', btnh: '#0258a8',
    add: '#587c0c', del: '#ad0707', mod: '#895503', unt: '#007100', addbg: 'rgba(46,160,67,.14)', delbg: 'rgba(207,34,46,.12)',
    addbg2: 'rgba(46,160,67,.28)', delbg2: 'rgba(207,34,46,.26)', emp: 'rgba(0,0,0,.035)', ln: '#8a8a8a', shadow: 'rgba(0,0,0,.2)',
    menu: '#ffffff', menubd: '#c8c8c8', menuhov: '#005fb8', lanes: ['#0b6bcb', '#a626a4', '#00897b', '#b26a00', '#d23d3d', '#558b2f'],
    code: { kw: '#0000ff', ctl: '#af00db', str: '#a31515', fn: '#795e26', ty: '#267f99', cm: '#008000', num: '#098658', va: '#001080', cn: '#0070c1' },
  },
}

export const alpha = (hex, a) => hex + Math.round(a * 255).toString(16).padStart(2, '0')

export function cssVars(t) {
  return `--bg:${t.bg};--side:${t.side};--bd:${t.bd};--fg:${t.fg};--mut:${t.mut};--dim:${t.dim};--acc:${t.acc};--hov:${t.hov};--sel:${t.sel};--selbd:${t.selbd};--inp:${t.inp};--ibd:${t.ibd};--btn:${t.btn};--btnh:${t.btnh};--add:${t.add};--del:${t.del};--mod:${t.mod};--unt:${t.unt};--addbg:${t.addbg};--delbg:${t.delbg};--addbg2:${t.addbg2};--delbg2:${t.delbg2};--emp:${t.emp};--ln:${t.ln};--shadow:${t.shadow};--menu:${t.menu};--menubd:${t.menubd};--menuhov:${t.menuhov}`
}
