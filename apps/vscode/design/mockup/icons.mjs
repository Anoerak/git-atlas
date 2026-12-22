// Inline sprite, 16px grid, stroke icons.
const S = (id, body) => `<symbol id="i-${id}" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">${body}</symbol>`

export const SPRITE = `<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>
${S('branch', '<circle cx="4.5" cy="3.5" r="1.6"/><circle cx="4.5" cy="12.5" r="1.6"/><circle cx="11.5" cy="5" r="1.6"/><path d="M4.5 5.1v5.8M11.5 6.6v.4a2.6 2.6 0 0 1-2.6 2.6H7.5a3 3 0 0 0-3 3"/>')}
${S('commit', '<circle cx="8" cy="8" r="2.8"/><path d="M1.5 8h3.7M10.8 8h3.7"/>')}
${S('tag', '<path d="M2.5 2.5h5.2l6 6-5.2 5.2-6-6z"/><circle cx="5.4" cy="5.4" r=".9"/>')}
${S('cloud', '<path d="M4.6 12.5a3 3 0 0 1-.4-6 4 4 0 0 1 7.6 1.1 2.5 2.5 0 0 1-.4 4.9z"/>')}
${S('up', '<path d="M8 13V3M4.2 6.8 8 3l3.8 3.8"/>')}
${S('down', '<path d="M8 3v10M4.2 9.2 8 13l3.8-3.8"/>')}
${S('sync', '<path d="M13.2 6.2A5.2 5.2 0 0 0 3.7 4.4M3.2 2v2.7h2.7M2.8 9.8a5.2 5.2 0 0 0 9.5 1.8M12.8 14v-2.7h-2.7"/>')}
${S('search', '<circle cx="7" cy="7" r="4.2"/><path d="m10.2 10.2 3.8 3.8"/>')}
${S('filter', '<path d="M2 3.2h12L9.6 8.6v4.2l-3.2-1.6V8.6z"/>')}
${S('chev-d', '<path d="m4 6 4 4 4-4"/>')}
${S('chev-r', '<path d="m6 4 4 4-4 4"/>')}
${S('plus', '<path d="M8 3v10M3 8h10"/>')}
${S('check', '<path d="m3 8.6 3.2 3L13 4.6"/>')}
${S('x', '<path d="m4 4 8 8M12 4l-8 8"/>')}
${S('dots', '<circle cx="3.5" cy="8" r=".9" fill="currentColor"/><circle cx="8" cy="8" r=".9" fill="currentColor"/><circle cx="12.5" cy="8" r=".9" fill="currentColor"/>')}
${S('copy', '<rect x="5.5" y="5.5" width="8" height="8" rx="1.5"/><path d="M3 10.5V4a1 1 0 0 1 1-1h6.5"/>')}
${S('file', '<path d="M4 1.8h5l3.5 3.5v8.9H4z"/><path d="M9 1.8v3.6h3.5"/>')}
${S('folder', '<path d="M1.8 3.8h4.4l1.4 1.6h6.6v7.4H1.8z"/>')}
${S('stash', '<rect x="2" y="2.6" width="12" height="3.2" rx=".8"/><path d="M3 5.8v7.4h10V5.8M6.4 9h3.2"/>')}
${S('compare', '<path d="M2.5 5h10M9.6 2l3 3-3 3M13.5 11h-10M6.4 8l-3 3 3 3"/>')}
${S('expand', '<path d="M9 2.2h4.8V7M13.8 2.2 8 8M12 10v3.8H2.2V4H6"/>')}
${S('undo', '<path d="M3 6.5h6.2a3.6 3.6 0 0 1 0 7.2H5.5M5.6 3.4 2.6 6.5l3 3.1"/>')}
${S('open', '<path d="M6.5 3H3v10h10V9.5M9 3h4v4M13 3 7.5 8.5"/>')}
${S('list', '<path d="M3 4h10M3 8h10M3 12h10"/>')}
${S('tree', '<path d="M3 3h5M6 8h7M6 13h7M4 3.5v9.5M4 8h2M4 13h2"/>')}
${S('merge', '<circle cx="4.5" cy="3.5" r="1.6"/><circle cx="4.5" cy="12.5" r="1.6"/><circle cx="11.5" cy="10" r="1.6"/><path d="M4.5 5.1v5.8M4.5 7c0 2 2 3 5.4 3"/>')}
${S('sparkle', '<path d="M8 1.8 9.4 6 13.6 7.4 9.4 8.8 8 13 6.6 8.8 2.4 7.4 6.6 6z"/>')}
${S('lens', '<circle cx="8" cy="8" r="5.3"/><circle cx="8" cy="8" r="1.8" fill="currentColor"/>')}
${S('atlas', '<circle cx="4" cy="3.4" r="1.7" fill="currentColor"/><circle cx="4" cy="12.6" r="1.7" fill="currentColor"/><circle cx="12" cy="7.6" r="1.7" fill="currentColor"/><path d="M4 5.1v5.8M12 9.3c0 2-2 3.3-5 3.3M4 5.1c0 1.6 1.4 2.5 3.5 2.5H10"/>')}
${S('files', '<path d="M5 2h5l3 3v8H5z"/><path d="M3 4.5V14h7.5"/>')}
${S('pr', '<circle cx="4.5" cy="3.5" r="1.6"/><circle cx="4.5" cy="12.5" r="1.6"/><circle cx="11.5" cy="12.5" r="1.6"/><path d="M4.5 5.1v5.8M11.5 10.9V6a2 2 0 0 0-2-2H8M9.6 2.2 8 4l1.6 1.8"/>')}
${S('run', '<path d="m4.5 2.5 8 5.5-8 5.5z"/>')}
${S('ext', '<rect x="2.5" y="8.5" width="5" height="5" rx=".6"/><rect x="2.5" y="2.5" width="5" height="5" rx=".6"/><rect x="8.5" y="8.5" width="5" height="5" rx=".6"/><path d="m9 2.8 4 0 0 4"/>')}
${S('user', '<circle cx="8" cy="5.6" r="2.6"/><path d="M2.8 14c.4-3 2.4-4.4 5.2-4.4s4.8 1.4 5.2 4.4"/>')}
${S('gear', '<path d="M6.45 2.93 L6.86 1.19 L9.14 1.19 L9.55 2.93 L10.49 3.32 L12.01 2.38 L13.62 3.99 L12.68 5.51 L13.07 6.45 L14.81 6.86 L14.81 9.14 L13.07 9.55 L12.68 10.49 L13.62 12.01 L12.01 13.62 L10.49 12.68 L9.55 13.07 L9.14 14.81 L6.86 14.81 L6.45 13.07 L5.51 12.68 L3.99 13.62 L2.38 12.01 L3.32 10.49 L2.93 9.55 L1.19 9.14 L1.19 6.86 L2.93 6.45 L3.32 5.51 L2.38 3.99 L3.99 2.38 L5.51 3.32z"/><circle cx="8" cy="8" r="2.1"/>')}
${S('sidebar', '<rect x="2" y="2.5" width="12" height="11" rx="1.6"/><path d="M6.2 2.5v11"/>')}
${S('lay-side', '<rect x="2" y="3" width="12" height="10" rx="1.4"/><path d="M6 3v10"/>')}
${S('lay-panel', '<rect x="2" y="3" width="12" height="10" rx="1.4"/><path d="M2 9.5h12"/>')}
${S('lay-sec', '<rect x="2" y="3" width="12" height="10" rx="1.4"/><path d="M10 3v10"/>')}
${S('swap', '<path d="M3 5.5h10M10.2 2.7 13 5.5l-2.8 2.8M13 10.5H3M5.8 7.7 3 10.5l2.8 2.8"/>')}
${S('eye', '<path d="M1.5 8S4 3.5 8 3.5 14.5 8 14.5 8 12 12.5 8 12.5 1.5 8 1.5 8z"/><circle cx="8" cy="8" r="2"/>')}
${S('pin', '<path d="m9.6 2.2 4.2 4.2-2 .6-2.6 2.6.3 3-1 1-2.7-2.7L2.6 14M10 6.5l-3 3"/>')}
${S('warn', '<path d="M8 2.2 14.4 13.3H1.6z"/><path d="M8 6.6v3.2M8 11.6v.1"/>')}
${S('sliders', '<path d="M2.5 4.5h6M12.5 4.5h1M2.5 11.5h1M7.5 11.5h6"/><circle cx="10.5" cy="4.5" r="1.7"/><circle cx="5.5" cy="11.5" r="1.7"/>')}
${S('focus', '<path d="M2 5.5V3.4A1.4 1.4 0 0 1 3.4 2h2.1M10.5 2h2.1A1.4 1.4 0 0 1 14 3.4v2.1M14 10.5v2.1a1.4 1.4 0 0 1-1.4 1.4h-2.1M5.5 14H3.4A1.4 1.4 0 0 1 2 12.6v-2.1"/><circle cx="8" cy="8" r="2"/>')}
${S('cherry', '<circle cx="4.8" cy="11.6" r="2.3"/><circle cx="11" cy="12" r="2.1"/><path d="M4.8 9.3C5.2 6 7.4 3.6 11.4 2.6M11 9.9c.1-3 .3-5.4.4-7.3M11.4 2.6l2.3.5"/>')}
${S('route', '<circle cx="3.8" cy="3.8" r="1.6"/><circle cx="12.2" cy="12.2" r="1.6"/><path d="M5.4 3.8h4.4a2.4 2.4 0 0 1 0 4.8H6.2a2.4 2.4 0 0 0 0 4.8h4.4"/>')}
${S('move', '<path d="M8 2v12M2 8h12M8 2 6.2 3.8M8 2l1.8 1.8M8 14l-1.8-1.8M8 14l1.8-1.8M2 8l1.8-1.8M2 8l1.8 1.8M14 8l-1.8-1.8M14 8l-1.8 1.8"/>')}
${S('grip', '<circle cx="6" cy="3.6" r=".95" fill="currentColor" stroke="none"/><circle cx="10" cy="3.6" r=".95" fill="currentColor" stroke="none"/><circle cx="6" cy="8" r=".95" fill="currentColor" stroke="none"/><circle cx="10" cy="8" r=".95" fill="currentColor" stroke="none"/><circle cx="6" cy="12.4" r=".95" fill="currentColor" stroke="none"/><circle cx="10" cy="12.4" r=".95" fill="currentColor" stroke="none"/>')}
${S('pencil', '<path d="M2.6 13.4l.8-3.2 7.5-7.5 2.4 2.4-7.5 7.5z"/><path d="M9.2 4.4l2.4 2.4"/>')}
${S('trash', '<path d="M2.8 4.4h10.4M6.2 4.4V2.9h3.6v1.5M4.2 4.4l.6 8.7h6.4l.6-8.7M6.8 7v3.8M9.2 7v3.8"/>')}
${S('rebase', '<circle cx="4" cy="3.8" r="1.6"/><circle cx="4" cy="12.2" r="1.6"/><path d="M4 5.4v5.2M8 3.8h3a2 2 0 0 1 2 2v4.2M10.9 8.6l2.1 2.2 2.1-2.2"/>')}
${S('lock', '<rect x="3.4" y="7" width="9.2" height="6.6" rx="1.3"/><path d="M5.5 7V5.3a2.5 2.5 0 0 1 5 0V7"/>')}
${S('skip', '<path d="M3 3.4l6.2 4.6L3 12.6zM12 3.4v9.2"/>')}
${S('pr-draft', '<circle cx="4.5" cy="3.5" r="1.6" stroke-dasharray="1.8 1.4"/><circle cx="4.5" cy="12.5" r="1.6" stroke-dasharray="1.8 1.4"/><circle cx="11.5" cy="12.5" r="1.6" stroke-dasharray="1.8 1.4"/><path d="M4.5 5.1v5.8M11.5 10.9V6" stroke-dasharray="1.8 1.4"/>')}
${S('clock', '<circle cx="8" cy="8" r="5.6"/><path d="M8 4.8V8l2.2 1.5"/>')}
${S('changes', '<rect x="2.2" y="2.4" width="11.6" height="11.2" rx="2"/><path d="M5.4 8h5.2"/>')}
${S('approved', '<path d="m1.6 8.6 3 3L10.4 5M6.6 11.2l.8.8 6-7"/>')}
${S('spinner', '<path d="M8 2.2a5.8 5.8 0 1 1-5.8 5.8"/>')}
${S('ok', '<circle cx="8" cy="8" r="5.8"/><path d="m5.4 8.3 1.8 1.8 3.4-3.6"/>')}
${S('fail', '<circle cx="8" cy="8" r="5.8"/><path d="m5.9 5.9 4.2 4.2M10.1 5.9l-4.2 4.2"/>')}
${S('queued', '<circle cx="8" cy="8" r="5.8" stroke-dasharray="2 1.6"/>')}
${S('bell', '<path d="M3.6 11.4h8.8l-1.2-1.8V7a3.2 3.2 0 0 0-6.4 0v2.6zM6.7 13.5a1.4 1.4 0 0 0 2.6 0"/>')}
${S('inbox', '<path d="M2 9.4h3.6l.8 1.9h3.2l.8-1.9H14M3.5 3h9L14 9.4V13H2V9.4z"/>')}
${S('mute', '<path d="M3.6 11.4h8.8l-1.2-1.8V7a3.2 3.2 0 0 0-6.4 0v2.6zM2.4 2.4l11.2 11.2"/>')}
${S('merged', '<circle cx="4.5" cy="3.5" r="1.6"/><circle cx="4.5" cy="12.5" r="1.6"/><circle cx="11.5" cy="8" r="1.6"/><path d="M4.5 5.1v5.8M4.5 6.2c0 1.4 1.2 1.8 5.4 1.8"/>')}
${S('sort', '<path d="m5 6.4 3-3 3 3M5 9.6l3 3 3-3"/>')}
${S('issue', '<circle cx="8" cy="8" r="5.8"/><circle cx="8" cy="8" r="1.2" fill="currentColor" stroke="none"/>')}
${S('comment', '<path d="M2.6 3.4h10.8v7H8.4L5.4 13v-2.6H2.6z"/>')}
${S('graph', '<circle cx="4" cy="3.5" r="1.5"/><circle cx="4" cy="12.5" r="1.5"/><circle cx="11.5" cy="8" r="1.5"/><path d="M4 5v6M4 5c0 2.2 2.6 3 6 3"/>')}
${S('fold', '<path d="M3 5.5h10M3 10.5h10M6 3l2 2.5L10 3M6 13l2-2.5L10 13"/>')}
</defs></svg>`

export const ic = (name, cls = 'ic') => `<svg class="${cls}" aria-hidden="true"><use href="#i-${name}"/></svg>`
