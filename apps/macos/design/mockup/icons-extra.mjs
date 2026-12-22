// Symbols the VS Code boards did not need. Same 16px stroke grid as icons.mjs.
const S = (id, body) => `<symbol id="i-${id}" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">${body}</symbol>`

export const SPRITE_EXTRA = `<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>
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
${S('window', '<rect x="1.8" y="2.6" width="12.4" height="10.8" rx="1.8"/><path d="M1.8 5.6h12.4"/>')}
${S('graph', '<circle cx="4" cy="3.5" r="1.5"/><circle cx="4" cy="12.5" r="1.5"/><circle cx="11.5" cy="8" r="1.5"/><path d="M4 5v6M4 5c0 2.2 2.6 3 6 3"/>')}
${S('sort', '<path d="m5 6.4 3-3 3 3M5 9.6l3 3 3-3"/>')}
${S('stop', '<rect x="4" y="4" width="8" height="8" rx="1.4"/>')}
${S('mute', '<path d="M3.6 11.4h8.8l-1.2-1.8V7a3.2 3.2 0 0 0-6.4 0v2.6zM2.4 2.4l11.2 11.2"/>')}
${S('merged', '<circle cx="4.5" cy="3.5" r="1.6"/><circle cx="4.5" cy="12.5" r="1.6"/><circle cx="11.5" cy="8" r="1.6"/><path d="M4.5 5.1v5.8M4.5 6.2c0 1.4 1.2 1.8 5.4 1.8"/>')}
${S('wifi', '<path d="M2 6.2a8.2 8.2 0 0 1 12 0M4.2 8.8a5.2 5.2 0 0 1 7.6 0M6.5 11.3a2 2 0 0 1 3 0"/>')}
${S('battery', '<rect x="1.8" y="4.6" width="11" height="6.8" rx="1.6"/><path d="M14.4 7v2"/><rect x="3.4" y="6.2" width="6.2" height="3.6" rx=".6" fill="currentColor" stroke="none"/>')}
${S('apple-dot', '<circle cx="8" cy="8" r="3" fill="currentColor" stroke="none"/>')}
</defs></svg>`
