// Styles for the tree boards (15 to 25): hover cards, focus, simplify, menus, dialogs, drag, pins.
// One rule per line on purpose: the template engine reads double braces as holes.
export const TREE_CSS = `
.row.hv{background:var(--hov)}
.row.dm .rt,.row.dm .col-a,.row.dm .col-d,.row.dm .col-h{opacity:.32}
.row.drop{outline:1.5px dashed var(--acc);outline-offset:-2px;background:color-mix(in srgb,var(--acc) 14%,transparent)}
.bg.ghosted{opacity:.3;border-style:dashed}
.nv.hv{background:var(--hov)}
.ib.on{background:var(--sel);color:var(--fg);box-shadow:inset 0 0 0 1px var(--selbd)}
.nw+.ic{margin-left:0}
.nw+kbd{margin-left:0}
.nv.pnv .t b{font-weight:500;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.nv.hv .ic.eye{opacity:1}
.pn{display:inline-flex;flex:none;color:var(--acc)}
.pn .ic{width:12px;height:12px}
.av.st2{margin-left:-6px;box-shadow:0 0 0 2px var(--bg)}
.av.st2:first-child{margin-left:0}
.col-a .av.st2+.sj,.col-a .av+.sj{margin-left:2px}
.rn-l{display:inline-flex;align-items:center;gap:6px;flex:none;color:var(--fg);font-weight:500}
.rn-l .ic{width:13px;height:13px;color:var(--mut)}
.rn-x{margin-left:auto;display:inline-flex;align-items:center;gap:5px;flex:none;color:var(--acc);font-size:12px;padding-right:8px}
.rn-x .ic{width:12px;height:12px}
.row.run .mt{margin-left:4px}
.dsep{display:flex;align-items:center;height:22px;width:100%}
.dsep span{font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;font-weight:600;color:var(--dim);padding-right:10px;white-space:nowrap}
.dsep i{flex:1;height:1px;background:var(--bd)}
.dsep em{font-style:normal;font-size:11px;color:var(--dim);padding:0 14px 0 10px}
.hc{position:absolute;z-index:6;width:344px;background:var(--menu);border:1px solid var(--menubd);border-radius:10px;box-shadow:0 12px 34px var(--shadow);font-size:12.5px;overflow:hidden}
.hc-h{display:flex;align-items:center;gap:8px;padding:11px 12px 0;color:var(--mut);font-size:12px}
.hc-h b{color:var(--fg);font-weight:600}
.hc-h .ic{width:15px;height:15px;color:var(--acc)}
.hc-h .r{margin-left:auto;font-size:11.5px;color:var(--dim)}
.hc-s{padding:7px 12px 0;font-size:13.5px;font-weight:600;line-height:1.35}
.hc-m{padding:5px 12px 0;color:var(--mut);font-size:12px;line-height:1.5}
.hc-c{display:flex;gap:6px;flex-wrap:wrap;padding:9px 12px 0}
.hc-sec{margin-top:10px;border-top:1px solid var(--menubd);padding:8px 12px 9px}
.hc-k{display:flex;align-items:center;margin-bottom:5px;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600}
.hc-k span{margin-left:auto;text-transform:none;letter-spacing:0;font-weight:400;font-size:11.5px;color:var(--mut)}
.hc-k .a{color:var(--add)}
.hc-k .d{color:var(--del)}
.hc-f{display:flex;align-items:center;gap:7px;height:21px;font-size:12px}
.hc-f .fn{font-size:12px}
.hc-f .fd{font-size:11px}
.hc-n{display:flex;align-items:center;gap:6px;margin-top:7px;color:var(--mut);font-size:12px}
.hc-n .ic{width:13px;height:13px;color:var(--dim)}
.hc-foot{display:flex;gap:14px;padding:7px 12px;border-top:1px solid var(--menubd);background:var(--side);color:var(--dim);font-size:11.5px}
.hc-foot kbd{font:11px system-ui;border:1px solid var(--ibd);border-radius:4px;padding:0 4px;margin-right:3px}
.kv{display:flex;gap:10px;padding:3px 12px;font-size:12px;line-height:1.45}
.kv .k{width:78px;flex:none;color:var(--dim)}
.kv .v{flex:1;min-width:0}
.kv small{display:block;color:var(--mut);font-size:11.5px}
.kv .u{color:var(--add)}
.kv .dn{color:var(--mod)}
.kv .w{color:var(--mod);display:flex;align-items:center;gap:6px}
.kv .w .ic{width:13px;height:13px;flex:none}
.spk{display:flex;align-items:flex-end;gap:2px;height:24px}
.spk i{width:11px;border-radius:2px;background:var(--acc);display:block}
.spk i.z{background:var(--ibd)}
.chip.cur{background:var(--acc);border-color:var(--acc);color:#fff}
.tip2{position:absolute;z-index:6;display:flex;align-items:center;gap:8px;height:30px;padding:0 11px;background:var(--menu);border:1px solid var(--menubd);border-radius:8px;box-shadow:0 8px 24px var(--shadow);font-size:12px;white-space:nowrap}
.tip2 .ic{width:14px;height:14px;color:var(--acc)}
.tip2 span{color:var(--mut)}
.pop{position:absolute;z-index:6;width:318px;background:var(--menu);border:1px solid var(--menubd);border-radius:10px;box-shadow:0 12px 34px var(--shadow);padding:4px 0 6px;font-size:12.5px}
.pop-h{display:flex;align-items:baseline;gap:8px;padding:8px 14px 4px;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;font-weight:600;color:var(--dim)}
.pop-h span{text-transform:none;letter-spacing:0;font-weight:400;font-size:11px}
.pop-r{display:flex;align-items:flex-start;gap:12px;padding:6px 14px}
.pop-r .l{flex:1;min-width:0}
.pop-r small{display:flex;align-items:center;gap:5px;flex-wrap:wrap;margin-top:2px;color:var(--mut);font-size:11.5px;line-height:1.4}
.tsw{position:relative;flex:none;width:30px;height:17px;border-radius:9px;background:var(--ibd);margin-top:1px}
.tsw:after{content:"";position:absolute;top:2px;left:2px;width:13px;height:13px;border-radius:50%;background:#fff}
.tsw.on{background:var(--acc)}
.tsw.on:after{left:15px}
.stp{display:inline-flex;align-items:center;height:20px;border:1px solid var(--ibd);border-radius:5px;background:var(--inp);font-size:12px;color:var(--fg)}
.stp b{font-weight:400;min-width:22px;text-align:center}
.stp i{font-style:normal;width:18px;text-align:center;color:var(--mut)}
.nw{margin-left:auto;margin-right:2px;padding:0 5px;border:1px solid var(--acc);border-radius:8px;font:600 9.5px/14px system-ui;letter-spacing:.05em;text-transform:uppercase;color:var(--acc)}
.mi.hv .nw{border-color:#fff;color:#fff}
.mi.dis{color:var(--dim)}
.mi small{margin-left:auto;font-size:11.5px;color:var(--dim)}
.mi .sw2{width:13px;height:13px;margin-right:2px;color:var(--mut)}
.mi.hv .ic{color:#fff}
.dlg.md{width:700px}
.dlg.sm{width:600px}
.tl{padding:2px 4px 0 26px}
.tl-i{position:relative;padding:0 0 13px;font-size:12.5px;line-height:1.45}
.tl-i:before{content:"";position:absolute;left:-19px;top:4px;width:10px;height:10px;border-radius:50%;background:var(--acc)}
.tl-i:after{content:"";position:absolute;left:-15px;top:16px;bottom:-4px;width:2px;background:var(--bd)}
.tl-i:last-child:after{display:none}
.tl-i.no:before{background:transparent;border:2px dashed var(--dim);width:6px;height:6px}
.tl-i b{font-weight:600}
.tl-i small{display:block;color:var(--mut);font-size:11.5px;margin-top:1px}
.tl-i .chip{height:18px;font-size:10.5px;margin-left:4px}
.stats{display:flex;gap:8px}
.stats .card{min-width:0}
.chips{display:flex;gap:6px;flex-wrap:wrap}
.chips .chip{height:22px;font-size:11.5px;gap:5px}
.chips .chip.off{color:var(--dim);border-style:dashed}
.lbl{font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600;margin-bottom:6px;display:block}
.pv-r .ic.e{color:var(--del)}
.pv-r .ic.m{color:var(--mut)}
.pv-r small.mono{font-size:11px}
.pb.off{opacity:.4}
.sel.tgt{height:34px;padding:0 10px;flex:1}
.sel.tgt .tx{flex:1;min-width:0}
.sel.tgt .l{display:block;font-size:10px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);line-height:1}
.sel.tgt .v{display:block;font-weight:600;line-height:1.3}
.cm-msg{border:1px solid var(--bd);border-radius:7px;padding:8px 10px;font:11.5px/1.55 "SF Mono",Menlo,monospace;color:var(--mut);background:var(--bg)}
.cm-msg b{color:var(--fg);font-weight:600}
.ghost{position:absolute;z-index:7;transform:rotate(-2deg);filter:drop-shadow(0 6px 10px var(--shadow))}
.ghost .bg{height:22px;font-size:12px;padding:0 9px}
.ghost .bg{background:color-mix(in srgb,currentColor 20%,var(--menu))!important}
.dragtip{position:absolute;z-index:7;display:flex;flex-direction:column;gap:1px;padding:7px 11px;background:var(--menu);border:1px solid var(--acc);border-radius:8px;box-shadow:0 8px 24px var(--shadow);font-size:12px;white-space:nowrap}
.dragtip small{color:var(--mut);font-size:11.5px}
.dragtip .ic{width:13px;height:13px;color:var(--acc);vertical-align:-2px;margin-right:5px}
.pinbar{display:flex;align-items:center;gap:10px;padding:9px 12px;border-bottom:1px solid var(--bd);background:color-mix(in srgb,var(--acc) 9%,transparent);font-size:12px;color:var(--mut);line-height:1.4}
.pinbar>.ic{color:var(--acc);flex:none}
.pinbar>span{flex:1;min-width:0}
.pinbar b{color:var(--fg);font-weight:600}
.nv.pnv{height:40px;padding-left:12px;align-items:center}
.nv.pnv .t{display:flex;flex-direction:column;line-height:1.3}
.nv.pnv small{font-size:11px;color:var(--mut);overflow:hidden;text-overflow:ellipsis}
.nv.pnv .ic{color:var(--acc)}
.nv.pnv.on{background:var(--sel)}
`
