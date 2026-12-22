// Styles for boards 32 to 40. One rule per line on purpose: the template engine reads double braces as holes.
export const PR_CSS = `
.s-waiting,.k-running{color:var(--mod)}
.s-changes,.k-conflict{color:#d18616}
.s-approved,.k-passing{color:var(--add)}
.s-draft,.k-none{color:var(--dim)}
.k-failing{color:var(--del)}
.pr-st,.pr-ci{display:inline-flex;flex:none;align-items:center;justify-content:center}
.pr-st .ic{width:16px;height:16px}
.pr-ci .ic{width:14px;height:14px}
.pr-navtop{padding:8px 10px 6px;flex:none}
.pr-navtop .seg button{padding:0 7px;gap:5px}
.md{height:40px;flex:none;display:flex;align-items:center;padding:0 10px;border-bottom:1px solid var(--bd)}
.pr-mode{flex:1}
.pr-mode button{flex:1;justify-content:center;gap:6px;padding:0 8px;white-space:nowrap}
.pr-mode button .ic{width:14px;height:14px}
.pr-sl{height:30px;flex:none;display:flex;align-items:center;gap:7px;padding:0 12px;font-size:12px;color:var(--mut);border-bottom:1px solid var(--bd);white-space:nowrap;overflow:hidden}
.pr-sl button{font-size:12px;color:var(--fg)}
.pr-sl button:hover{text-decoration:underline}
.pr-sl button.k-failing{color:var(--del)}
.pr-sl button.s-changes{color:#d18616}
.pr-sl i{font-style:normal;color:var(--dim)}
.pr-sl .sp{flex:1}
.hdr.warn i{background:var(--acc);border-color:var(--acc);color:#fff}
.pr-row{display:flex;gap:10px;align-items:flex-start;width:100%;padding:8px 12px 8px 14px;position:relative;text-align:left}
.pr-row:hover{background:var(--hov)}
.pr-row.is-on{background:var(--sel)}
.pr-row.is-on:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.pr-row .pr-st{margin-top:1px}
.pr-b{flex:1;min-width:0;display:flex;flex-direction:column;gap:3px}
.pr-l1{display:flex;align-items:center;gap:8px;min-width:0}
.pr-t{flex:1;min-width:0;font-size:13px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.pr-l2{display:flex;align-items:center;gap:6px;font-size:11.5px;color:var(--mut);white-space:nowrap;overflow:hidden}
.pr-l2 .av{width:15px;height:15px;font-size:7.5px;line-height:15px}
.pr-n{font-size:11.5px}
.pr-age{margin-left:auto;color:var(--dim);flex:none}
.pr-sheet{flex:none;display:flex;flex-direction:column;gap:7px;padding:12px 14px 12px;border-top:1px solid var(--bd);background:var(--bg);overflow:hidden}
.pr-ins{flex:1;min-height:0;display:flex;flex-direction:column;gap:8px;padding:14px 16px;overflow:hidden}
.pr-ih{display:flex;gap:9px;align-items:flex-start}
.pr-ih .pr-st{margin-top:2px}
.pr-ih h3{margin:0;font-size:14.5px;font-weight:600;line-height:1.35}
.pr-sheet .pr-ih h3{font-size:13.5px}
.pr-meta{font-size:12px;color:var(--mut)}
.pr-chips{display:flex;align-items:center;gap:6px;flex-wrap:wrap}
.pr-chip{display:inline-flex;align-items:center;height:20px;padding:0 7px;border-radius:5px;background:var(--hov);border:1px solid var(--bd);font-size:11px;color:var(--fg);max-width:200px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.pr-arrow{display:inline-flex;color:var(--dim)}
.pr-arrow .ic{width:12px;height:12px}
.pr-sum{margin-left:auto;font-size:11.5px;color:var(--mut);white-space:nowrap}
.pr-sum .a,.num .a{color:var(--add)}
.pr-sum .d{color:var(--del)}
.pr-kv{display:flex;gap:12px;font-size:12.5px;line-height:1.45}
.pr-kv>span:first-child{width:56px;flex:none;color:var(--mut)}
.pr-kv small{font-size:11.5px}
.pr-sec{display:flex;align-items:center;gap:8px;margin-top:4px;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;font-weight:600;color:var(--dim)}
.pr-sec span:not(.sp){text-transform:none;letter-spacing:0;font-weight:400;font-size:11.5px}
.pr-sec .sp{flex:1}
.pr-sec .ib{height:20px;min-width:20px}
.pr-ck{display:flex;align-items:center;gap:8px;height:23px;font-size:12.5px}
.pr-ck .ic{width:14px;height:14px;display:block}
.pr-ck .t{flex:1}
.pr-ck small{color:var(--mut);font-size:11px}
.pr-cks{display:flex;flex-wrap:wrap;gap:4px 12px}
.pr-cc{display:inline-flex;align-items:center;gap:5px;font-size:12px}
.pr-cc .ic{width:13px;height:13px}
.pr-cc span{color:var(--fg)}
.pr-files{display:flex;flex-direction:column;overflow:hidden;margin:0 -16px}
.pr-files .fi{height:23px}
.pr-files .fi.ind{padding-left:38px}
.pr-files .fi.dir{padding-left:12px;color:var(--mut);gap:6px}
.pr-files .fi.dir .ic{width:13px;height:13px}
.pr-dir .fn{font-size:12px;color:var(--fg)}
.pr-fc{font-size:11px;color:var(--dim);margin-left:4px}
.pr-act{display:flex;gap:6px;align-items:center;margin-top:auto;padding-top:6px}
.pr-act .pb{flex:none;padding:0 12px}
.pr-act .pb .ic{width:14px;height:14px}
.pr-nv .ic{width:14px;height:14px}
.pr-nv{padding-left:14px}
.pr-nv.on{background:var(--sel);font-weight:600}
.pr-nv.dim{color:var(--dim)}
.pr-cnt{font-size:11px;font-weight:600;min-width:18px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:var(--hov);border:1px solid var(--bd);color:var(--fg);padding:0 5px}
.pr-cnt.hot{background:var(--acc);border-color:var(--acc);color:#fff}
.pr-sort{display:inline-flex;margin-left:4px;color:var(--acc)}
.pr-sort .ic{width:11px;height:11px}
.pr-tr{display:flex;align-items:center;height:30px;width:100%;padding-left:10px;position:relative;font-size:12.5px;text-align:left}
.pr-tr:hover{background:var(--hov)}
.pr-tr.is-on{background:var(--sel)}
.pr-tr.is-on:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.pr-tr>span{flex:none;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.pr-tr .c-st,.pr-th .c-st{width:26px}
.pr-tr .c-n,.pr-th .c-n{width:50px;color:var(--mut);font-size:11.5px}
.pr-tr .c-t,.pr-th .c-t{flex:1;min-width:0;display:flex;align-items:center;gap:8px;padding-right:10px}
.pr-tr .c-t b{font-weight:400;overflow:hidden;text-overflow:ellipsis}
.pr-tr .c-r,.pr-th .c-r{width:96px;color:var(--mut)}
.pr-tr .c-a,.pr-th .c-a{width:112px;display:flex;align-items:center;gap:6px}
.pr-tr .c-a .av{width:16px;height:16px;font-size:7.5px;line-height:16px}
.pr-tr .c-v,.pr-th .c-v{width:84px}
.pr-tr .c-c,.pr-th .c-c{width:104px;display:flex;align-items:center;gap:6px}
.pr-tr .c-c .ic{width:14px;height:14px}
.pr-tr .c-u,.pr-th .c-u{width:76px;color:var(--dim);text-align:right;padding-right:12px}
.pr-th{padding-left:10px}
.pr-th>span{white-space:nowrap;padding-right:6px}
.pr-th>span{flex:none}
.pr-hint{color:var(--dim);font-style:normal;margin-left:6px;font-size:11px}
.pr-search{height:26px;width:190px;display:flex;align-items:center;gap:7px;padding:0 9px;border:1px solid var(--ibd);background:var(--inp);border-radius:6px;font-size:12.5px;color:var(--dim)}
.pr-search .ic{width:14px;height:14px;color:var(--mut)}
.pr-fresh{font-size:11.5px;color:var(--mut);display:flex;align-items:center;gap:4px;white-space:nowrap}
.pr-gh{display:flex;align-items:center;gap:8px;height:28px;padding:0 12px 0 10px;font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.05em;color:var(--mut);background:var(--side);border-top:1px solid var(--bd);border-bottom:1px solid var(--bd)}
.pr-gh .ic{width:13px;height:13px}
.pr-gh i{font-style:normal;min-width:18px;height:16px;line-height:16px;text-align:center;border-radius:8px;background:var(--hov);border:1px solid var(--bd);color:var(--fg);font-size:10.5px;letter-spacing:0;padding:0 5px}
.pr-gh.warn i{background:var(--acc);border-color:var(--acc);color:#fff}
`

export const INBOX_CSS = `
.in-row{display:flex;gap:9px;align-items:flex-start;width:100%;padding:8px 12px 8px 8px;position:relative;text-align:left}
.in-row:hover{background:var(--hov)}
.in-row.is-on{background:var(--sel)}
.in-row.is-on:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.in-dot{width:8px;height:8px;border-radius:50%;flex:none;margin-top:7px}
.in-dot.on{background:var(--acc)}
.in-k{display:inline-flex;flex:none;margin-top:1px}
.in-k .ic{width:16px;height:16px}
.in-row:not(.read) .pr-t{font-weight:600}
.in-row.read .pr-t{color:var(--mut)}
.in-row.read .in-k{opacity:.5}
.in-act{display:inline-flex;gap:2px;margin:-3px -4px -3px 0}
.in-act .ib{height:22px;min-width:22px;border:1px solid var(--ibd);background:var(--inp);color:var(--fg)}
.in-tr{display:flex;align-items:center;height:30px;width:100%;padding-left:8px;position:relative;font-size:12.5px;text-align:left}
.in-tr:hover{background:var(--hov)}
.in-tr.is-on{background:var(--sel)}
.in-tr.is-on:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.in-tr>span,.in-th>span{flex:none;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.in-tr .c-d,.in-th .c-d{width:18px}
.in-tr .c-k,.in-th .c-k{width:28px}
.in-tr .c-r,.in-th .c-r{width:104px;color:var(--mut)}
.in-tr .c-t,.in-th .c-t{flex:1;min-width:0;padding-right:10px}
.in-tr .c-w,.in-th .c-w{width:130px;color:var(--mut)}
.in-tr .c-u,.in-th .c-u{width:94px;text-align:right;padding-right:10px;color:var(--dim)}
.in-tr.read .c-t{color:var(--mut)}
.in-tr:not(.read) .c-t{font-weight:600}
.in-tr.read .in-k{opacity:.5}
.in-th{padding-left:8px}
.toast{position:absolute;left:272px;bottom:16px;z-index:6;display:flex;align-items:center;gap:12px;padding:9px 12px 9px 14px;background:var(--menu);border:1px solid var(--menubd);border-radius:8px;box-shadow:0 10px 30px var(--shadow);font-size:12.5px}
.toast .ic{width:15px;height:15px;color:var(--add)}
.toast button{color:var(--acc);font-weight:600;padding:0 4px}
`

export const LINK_CSS = `
.prc{display:inline-flex;align-items:center;gap:4px;height:18px;padding:0 6px;border-radius:9px;border:1px solid color-mix(in srgb,var(--mod) 55%,transparent);background:color-mix(in srgb,var(--mod) 12%,transparent);color:var(--mod);font-size:11px;font-weight:600;flex:none}
.prc .ic{width:11px;height:11px}
.prc b{font-weight:600;color:var(--fg)}
.prb{margin:10px 12px 0;padding:9px 12px 10px;border:1px solid var(--bd);border-radius:8px;background:var(--side);display:flex;flex-direction:column;gap:6px;flex:none}
.prb-h{display:flex;align-items:flex-start;gap:8px;font-size:12.5px;line-height:1.4}
.prb-h .pr-st .ic{width:15px;height:15px}
.prb-h b{font-weight:600;color:var(--dim)}
.prb-m{display:flex;gap:12px;font-size:11.5px;flex-wrap:wrap}
.prb-a{display:flex;gap:6px}
.prb-a .sel{height:24px;font-size:12px}
`

export const PRSET_CSS = `
.st-ban{margin:10px 12px 2px;padding:10px 12px;border:1px solid color-mix(in srgb,var(--acc) 60%,transparent);background:color-mix(in srgb,var(--acc) 10%,transparent);border-radius:8px;display:flex;flex-direction:column;gap:8px;font-size:12.5px;line-height:1.45}
.st-ban-h{display:flex;align-items:center;gap:8px;font-weight:600}
.st-ban-h .ic{width:16px;height:16px;color:var(--acc)}
.st-ban p{margin:0;color:var(--mut);font-size:12px}
.st-ban-a{display:flex;gap:6px}
.st-ban-a .sel{height:26px}
.st-tags{display:flex;flex-wrap:wrap;gap:5px;flex:1 1 100%;min-width:0}
.st-tag{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 6px 0 8px;border-radius:11px;background:var(--hov);border:1px solid var(--bd);font-size:11.5px}
.st-tag .ic{width:11px;height:11px;color:var(--mut)}
.st-tag.add{border-style:dashed;color:var(--acc);background:transparent;padding:0 8px}
.pr-gear-on .tools>.ib:last-child{background:var(--sel);color:var(--fg);box-shadow:inset 0 0 0 1px var(--selbd)}
`
