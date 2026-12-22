// Styles for the 0.3 boards: search, merge preview, dialogs, release notes.
// One rule per line on purpose: the template engine reads double braces as holes.
export const NEW_CSS = `
mark{background:rgba(234,92,0,.36);color:inherit;border-radius:2px;padding:0 1px}
.st.C{color:var(--del)}
.sr{padding:2px 10px 8px;display:flex;flex-direction:column;gap:8px;flex:none}
.sr-box{height:32px;display:flex;align-items:center;gap:8px;padding:0 5px 0 10px;border:1px solid var(--acc);background:var(--inp);border-radius:7px;min-width:0}
.sr-box>.ic{color:var(--mut)}
.sr-txt{flex:1;min-width:0;font-size:13px;color:var(--fg);white-space:nowrap}
.sr-caret{display:inline-block;width:1px;height:15px;background:var(--fg);vertical-align:-3px;margin-left:1px}
.sr-tg{height:22px;min-width:24px;padding:0 5px;border-radius:5px;display:inline-flex;align-items:center;justify-content:center;color:var(--mut);font:600 11.5px system-ui;border:1px solid transparent}
.sr-tg.on{background:var(--sel);border-color:var(--selbd);color:var(--fg)}
.sr-count{font-size:11.5px;color:var(--mut);padding:0 4px;white-space:nowrap}
.sr-modes{display:flex;gap:6px;flex-wrap:wrap}
.sr-mode{height:24px;padding:0 10px;border-radius:12px;border:1px solid var(--ibd);font-size:12px;color:var(--mut);display:inline-flex;align-items:center;gap:5px}
.sr-mode.on{background:var(--acc);border-color:var(--acc);color:#fff}
.sr-meta{font-size:11.5px;color:var(--mut);line-height:1.45}
.sr-meta b{color:var(--fg);font-weight:600}
.sr-row{display:flex;gap:9px;align-items:flex-start;padding:7px 12px 7px 14px;width:100%;position:relative}
.sr-row:hover{background:var(--hov)}
.sr-row.is-on,.row.is-on{background:var(--sel)}
.sr-row.is-on:before,.row.is-on:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.sr-row .av{margin-top:1px}
.sr-body{flex:1;min-width:0;display:flex;flex-direction:column;gap:3px}
.sr-sub{font-size:13px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.sr-l2{display:flex;align-items:center;gap:6px;font-size:11.5px;color:var(--mut);white-space:nowrap;overflow:hidden}
.sr-snip{font-size:11.5px;color:var(--mut);font-style:italic;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.sr-code{font:11.5px "SF Mono",Menlo,monospace;color:var(--mut);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.sr-code .a{color:var(--add)}
.sr-div{display:flex;align-items:center;gap:8px;height:28px;padding:0 14px;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600}
.sr-div:after{content:"";flex:1;height:1px;background:var(--bd)}
.sr-foot{padding:8px 14px;font-size:11.5px;color:var(--dim);border-top:1px solid var(--bd)}
.sr-go{margin-left:auto;color:var(--acc);display:inline-flex;align-items:center;gap:4px;font-size:11.5px}
.sr-go .ic{width:12px;height:12px}
.sel.on{border-color:var(--selbd);background:var(--sel)}
.tbl-sr .row{height:auto;padding:8px 0}
.mb{margin:0 10px;padding:9px 12px 10px;border:1px solid;border-radius:8px;display:flex;flex-direction:column;gap:6px;font-size:12.5px}
.mb.warn{border-color:color-mix(in srgb,var(--mod) 60%,transparent);background:color-mix(in srgb,var(--mod) 9%,transparent)}
.mb.ok{border-color:color-mix(in srgb,var(--add) 55%,transparent);background:color-mix(in srgb,var(--add) 8%,transparent)}
.mb-h{display:flex;align-items:center;gap:7px;font-weight:600}
.mb.warn .mb-h .ic{color:var(--mod)}
.mb.ok .mb-h .ic{color:var(--add)}
.mb-t{color:var(--mut);font-size:12px;line-height:1.5}
.mb-t b{color:var(--fg);font-weight:600}
.mb-f{display:flex;align-items:center;gap:7px;height:24px;font-size:12px}
.mb-f .ic{width:14px;height:14px;color:var(--del)}
.scrim{position:absolute;inset:0;z-index:9;background:rgba(0,0,0,.5);display:flex;align-items:center;justify-content:center}
.dlg{width:560px;background:var(--menu);border:1px solid var(--menubd);border-radius:10px;box-shadow:0 18px 50px var(--shadow);display:flex;flex-direction:column;overflow:hidden}
.dlg-h{display:flex;align-items:center;gap:9px;padding:14px 16px 4px;font-size:15px;font-weight:600}
.dlg-h .ic{width:18px;height:18px;color:var(--acc)}
.dlg-h .ib{margin-left:auto}
.dlg-s{padding:0 16px 12px 43px;color:var(--mut);font-size:12.5px}
.dlg-b{padding:4px 16px 14px;display:flex;flex-direction:column;gap:12px;font-size:12.5px}
.dlg-f{display:flex;align-items:center;gap:8px;padding:12px 16px;border-top:1px solid var(--menubd);background:var(--side)}
.dlg-f .pb{flex:none;padding:0 16px}
.dlg-f small{flex:1;color:var(--dim);font-size:11.5px;line-height:1.4}
.pv{border:1px solid var(--bd);border-radius:8px;overflow:hidden;background:var(--bg)}
.pv-r{display:flex;align-items:center;gap:9px;min-height:32px;padding:6px 12px;border-bottom:1px solid var(--bd)}
.pv-r:last-child{border-bottom:0}
.pv-r .ic{width:15px;height:15px;flex:none}
.pv-r .w{color:var(--mod)}
.pv-r .g{color:var(--add)}
.pv-r small{margin-left:auto;color:var(--mut);font-size:11.5px}
.rd{display:flex;align-items:flex-start;gap:9px;font-size:12.5px}
.rd i{width:15px;height:15px;border-radius:50%;border:1px solid var(--ibd);background:var(--inp);flex:none;margin-top:1px;display:flex;align-items:center;justify-content:center}
.rd.on i{border-color:var(--acc)}
.rd.on i:after{content:"";width:7px;height:7px;border-radius:50%;background:var(--acc)}
.rd.off{opacity:.5}
.rd small{display:block;color:var(--mut);font-size:11.5px;margin-top:1px}
.ck i.on{background:var(--acc);border-color:var(--acc);display:flex;align-items:center;justify-content:center}
.ck i .ic{width:11px;height:11px;color:#fff}
.dlg.wd{width:1000px;height:650px}
.rn{flex:1;display:flex;min-height:0}
.rn-o{width:262px;flex:none;border-right:1px solid var(--menubd);padding:14px 16px;display:flex;flex-direction:column;gap:14px;background:var(--side)}
.rn-o .l{font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600;margin-bottom:6px;display:block}
.rn-o .ck{color:var(--fg);font-size:12.5px}
.rn-o .seg{align-self:stretch}
.rn-o .seg button{flex:auto;justify-content:center;padding:0 8px;white-space:nowrap}
.rn-m{flex:1;min-width:0;display:flex;flex-direction:column}
.rn-t{height:38px;flex:none;display:flex;align-items:center;gap:8px;padding:0 12px;border-bottom:1px solid var(--menubd)}
.rn-src{flex:1;padding:14px 20px;font:12.5px/1.7 "SF Mono",Menlo,Consolas,monospace;white-space:pre;overflow:hidden;color:var(--fg)}
.md-l{min-height:21px}
.md-h{color:var(--acc);font-weight:700}
.md-c{color:var(--mod)}
.md-d{color:var(--dim)}
.md-m{color:var(--mut)}
.menu.chk .mi{padding-left:8px}
.mi .tk{width:13px;height:13px;margin:0;flex:none}
.mi .mv{margin-left:auto;color:var(--mut);font-size:12px}
.mi.hv .mv{color:#fff}
.mc{padding:3px 8px 6px 29px}
.mc .ml{height:22px;display:flex;align-items:center}
.mc .seg{width:100%}
.mc .seg button{flex:1;padding:0;justify-content:center}
.mh .mn{float:right;text-transform:none;letter-spacing:0;font-weight:400;color:var(--dim)}
.rail{width:30px;flex:none;border-right:1px solid var(--bd);background:var(--side);display:flex;flex-direction:column;align-items:center;gap:10px;padding:8px 0;color:var(--mut)}
.rail span{writing-mode:vertical-rl;font-size:11px;letter-spacing:.06em;text-transform:uppercase}
`
