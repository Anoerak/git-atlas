// Styles for the interactive rebase boards (26 to 31).
// One rule per line on purpose: the template engine reads double braces as holes.
export const REBASE_CSS = `
.rb{flex:1;display:flex;flex-direction:column;min-height:0;position:relative}
.rb-t{height:48px;flex:none;display:flex;align-items:center;gap:10px;padding:0 14px;border-bottom:1px solid var(--bd);background:var(--side)}
.rb-ti{display:flex;align-items:center;gap:8px;font-weight:600;font-size:14px;white-space:nowrap}
.rb-ti .ic{width:17px;height:17px;color:var(--acc)}
.rb-ar{color:var(--dim);display:inline-flex}
.rb-ar .ic{width:14px;height:14px}
.rb-sp{flex:1}
.rb-sw{display:inline-flex;align-items:center;gap:8px;font-size:12.5px;color:var(--fg);white-space:nowrap}
.rb-body{flex:1;display:flex;min-height:0}
.rb-list{flex:1;min-width:0;display:flex;flex-direction:column;border-right:1px solid var(--bd);position:relative}
.rb-cap{height:30px;flex:none;display:flex;align-items:center;gap:8px;padding:0 14px 0 14px;font-size:11.5px;color:var(--dim);border-bottom:1px solid var(--bd)}
.rb-cap .ic{width:13px;height:13px}
.rb-cap .sp{flex:1}
.rb-th{height:28px;flex:none;display:flex;align-items:center;padding:0 14px 0 0;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600;border-bottom:1px solid var(--bd)}
.rb-th span{flex:none}
.rb-rows{flex:1;position:relative;overflow:hidden}
.rb-r{display:flex;align-items:center;height:54px;position:relative;padding-right:14px;width:100%}
.rb-r:hover{background:var(--hov)}
.rb-r.rbs{background:var(--sel)}
.rb-r.rbs:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.rb-gr{width:22px;flex:none;display:flex;justify-content:center;color:var(--dim)}
.rb-gr .ic{width:14px;height:14px}
.rb-ln{flex:none}
.rb-ac{height:26px;width:104px;padding:0 8px;border-radius:6px;border:1px solid var(--ibd);display:inline-flex;align-items:center;gap:6px;font-size:12px;font-weight:600;flex:none;background:var(--inp);color:var(--fg)}
.rb-ac .ic{width:13px;height:13px}
.rb-ac .ic:last-child{margin-left:auto;color:var(--mut)}
.rb-ac.reword{color:#7cb7ff;background:color-mix(in srgb,#4da3ff 15%,transparent);border-color:color-mix(in srgb,#4da3ff 55%,transparent)}
.rb-ac.edit{color:var(--mod);background:color-mix(in srgb,var(--mod) 13%,transparent);border-color:color-mix(in srgb,var(--mod) 55%,transparent)}
.rb-ac.squash,.rb-ac.fixup{color:#6fd8c2;background:color-mix(in srgb,#4ec9b0 15%,transparent);border-color:color-mix(in srgb,#4ec9b0 55%,transparent)}
.rb-ac.drop{color:var(--del);background:color-mix(in srgb,var(--del) 13%,transparent);border-color:color-mix(in srgb,var(--del) 55%,transparent)}
.rb-ac.off{background:transparent;border-style:dashed;color:var(--dim)}
.rb-ac.hv{box-shadow:0 0 0 2px color-mix(in srgb,var(--acc) 45%,transparent)}
.rb-tx{flex:1;min-width:0;display:flex;flex-direction:column;gap:2px;padding:0 12px}
.rb-sj{font-size:13px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;display:flex;align-items:center;gap:6px}
.rb-sj .bg{flex:none}
.rb-tx small{font-size:11.5px;color:var(--mut);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;display:flex;align-items:center;gap:5px}
.rb-tx small s{color:var(--dim)}
.rb-tx small.w{color:var(--mod)}
.rb-tx small .ic{width:12px;height:12px;flex:none}
.rb-r.drp .rb-sj{text-decoration:line-through;color:var(--dim)}
.rb-r.lk{opacity:.62}
.rb-r.lk .rb-ac{border-style:dashed;color:var(--dim);background:transparent}
.rb-r.ph{opacity:.4;outline:1.5px dashed var(--ibd);outline-offset:-4px}
.rb-r.base .rb-sj{color:var(--mut)}
.rb-cl{width:26px;flex:none;display:flex;justify-content:center;color:var(--mut)}
.rb-cl .ic{width:14px;height:14px}
.rb-st{width:26px;flex:none;display:flex;justify-content:center}
.rb-st .ic{width:15px;height:15px}
.rb-st .g{color:var(--add)}
.rb-st .w{color:var(--mod)}
.rb-au{width:116px;flex:none;display:flex;align-items:center;gap:7px;font-size:12px;color:var(--mut)}
.rb-dt{width:76px;flex:none;font-size:12px;color:var(--mut)}
.rb-hs{width:68px;flex:none;font:11.5px "SF Mono",Menlo,monospace;color:var(--dim)}
.rb-dl{position:absolute;left:12px;right:12px;height:0;border-top:2px solid var(--acc);z-index:8}
.rb-dl:before{content:"";position:absolute;left:-4px;top:-5px;width:8px;height:8px;border-radius:50%;background:var(--acc)}
.rb-gh{position:absolute;z-index:6;display:flex;align-items:center;height:54px;background:var(--menu);border:1px solid var(--acc);border-radius:8px;box-shadow:0 12px 30px var(--shadow);transform:rotate(-.5deg)}
.rb-b{height:54px;flex:none;display:flex;align-items:center;gap:12px;padding:0 14px;border-top:1px solid var(--bd);background:var(--side)}
.rb-sum{flex:1;min-width:0;display:flex;align-items:center;gap:16px;font-size:12.5px;white-space:nowrap}
.rb-sum b{font-weight:600}
.rb-sum .tg{display:inline-flex;align-items:center;gap:5px;color:var(--mut)}
.rb-sum .tg .ic{width:13px;height:13px}
.rb-sum .tg.w{color:var(--mod)}
.rb-sum .tg.p{color:#6fd8c2}
.rb-sum .tg.b{color:#7cb7ff}
.rb-b .pb{flex:none;padding:0 18px}
.rb-p .dpn{width:100%;border-left:0;flex:1}
.rb-p{width:470px;flex:none;display:flex;flex-direction:column;min-height:0;background:var(--bg)}
.rb-ph{padding:14px 16px 2px;display:flex;align-items:center;gap:8px}
.rb-fl{margin:10px 16px 0;border:1px solid var(--ibd);background:var(--inp);border-radius:7px;padding:7px 10px;font-size:13px;line-height:1.5}
.rb-fl.foc{border-color:var(--acc)}
.rb-fl.tall{min-height:96px;color:var(--mut)}
.rb-fl .rb-cur{display:inline-block;width:1px;height:15px;background:var(--fg);vertical-align:-3px;margin-left:1px}
.rb-lb{margin:12px 16px 0;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600;display:flex;align-items:center}
.rb-lb span{margin-left:auto;text-transform:none;letter-spacing:0;font-weight:400;font-size:11.5px;color:var(--mut)}
.rb-sr{margin:6px 16px 0;border:1px solid var(--bd);border-radius:8px;overflow:hidden}
.rb-sr-r{display:flex;align-items:center;gap:9px;min-height:38px;padding:6px 12px;border-bottom:1px solid var(--bd);font-size:12.5px}
.rb-sr-r:last-child{border-bottom:0}
.rb-sr-r .sj{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rb-sr-r small{color:var(--dim);font:11px "SF Mono",Menlo,monospace}
.rb-sr-r .ib{width:auto;padding:0 8px;font-size:11.5px;color:var(--acc)}
.rb-note{margin:10px 16px 0;font-size:12px;line-height:1.5;color:var(--mut)}
.rb-note b{color:var(--fg);font-weight:600}
.rb-pk{position:absolute;z-index:8;width:336px;background:var(--menu);border:1px solid var(--menubd);border-radius:10px;box-shadow:0 12px 34px var(--shadow);padding:5px 0 6px;font-size:12.5px}
.rb-pk-h{padding:7px 12px 4px;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;font-weight:600;color:var(--dim)}
.rb-pk-i{display:flex;align-items:flex-start;gap:10px;padding:6px 12px;position:relative}
.rb-pk-i .ic{width:15px;height:15px;margin-top:2px;flex:none;color:var(--mut)}
.rb-pk-i .l{flex:1;min-width:0;line-height:1.35}
.rb-pk-i small{display:block;color:var(--mut);font-size:11.5px;margin-top:1px}
.rb-pk-i kbd{margin-left:auto;font:11px system-ui;border:1px solid var(--ibd);border-radius:4px;padding:0 5px;color:var(--mut)}
.rb-pk-i.on{background:var(--hov)}
.rb-pk-i.cur .ic{color:var(--acc)}
.rb-pk-i.dg .l b{color:var(--del)}
.rb-pk hr{border:0;border-top:1px solid var(--menubd);margin:4px 0}
.rb-bn{margin:0 16px;padding:9px 12px;border:1px solid;border-radius:8px;display:flex;flex-direction:column;gap:6px;font-size:12.5px}
.rb-bn.warn{border-color:color-mix(in srgb,var(--mod) 60%,transparent);background:color-mix(in srgb,var(--mod) 9%,transparent)}
.rb-bn .h{display:flex;align-items:center;gap:7px;font-weight:600}
.rb-bn.warn .h .ic{color:var(--mod)}
.rb-bn .h .ic{width:15px;height:15px}
.rb-bn p{margin:0;color:var(--mut);font-size:12px;line-height:1.5}
.rb-bn p b{color:var(--fg);font-weight:600}
.rb-bn .row2{display:flex;gap:8px;margin-top:2px}
.rbp{display:flex;flex-direction:column;gap:8px;padding:10px 10px 6px}
.rbp-h{display:flex;align-items:center;gap:8px;font-weight:600;font-size:13.5px}
.rbp-h .ic{width:16px;height:16px;color:var(--acc)}
.rbp-h small{margin-left:auto;font-weight:400;color:var(--mut);font-size:11.5px}
.rbp-bar{display:flex;gap:4px}
.rbp-bar i{flex:1;height:5px;border-radius:3px;background:var(--ibd)}
.rbp-bar i.d{background:var(--add)}
.rbp-bar i.c{background:var(--mod)}
.rbp-r{display:flex;gap:8px;font-size:12px;color:var(--mut);line-height:1.5}
.rbp-r b{color:var(--fg);font-weight:600}
.rbp-b{display:flex;gap:6px}
.rbp-b .pb{height:28px;flex:none;padding:0 12px}
.rbp-b .pb.dim{opacity:.45}
.rbp-b .pb.dg{color:var(--del)!important}
.st.C{color:var(--del)}
`
