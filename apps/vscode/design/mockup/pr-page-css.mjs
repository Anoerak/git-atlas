// The pull request page (boards 34 and 35). One rule per line on purpose.
export const PAGE_CSS = `
.pp{flex:1;min-width:0;display:flex;flex-direction:column;overflow:hidden;background:var(--bg)}
.pp-top{padding:16px 24px 0;display:flex;flex-direction:column;gap:9px}
.pp-title{display:flex;gap:10px;align-items:flex-start}
.pp-title .pr-st{margin-top:5px}
.pp-title .pr-st .ic{width:20px;height:20px}
.pp-title h1{margin:0;font-size:20px;font-weight:600;line-height:1.3}
.pp-num{color:var(--dim);font-weight:400;margin-left:4px}
.pp-sub{display:flex;align-items:center;gap:8px;font-size:12.5px;color:var(--mut);flex-wrap:wrap}
.pp-sub b{color:var(--fg);font-weight:600}
.pp-sub .av{width:18px;height:18px}
.pp-pill{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 9px;border-radius:11px;background:var(--add);color:#10240f;font-weight:600;font-size:12px}
.pp-pill .ic{width:13px;height:13px}
.pp-tabs{display:flex;gap:2px;padding:6px 24px 0;border-bottom:1px solid var(--bd);margin-top:6px}
.pp-tabs button{height:34px;padding:0 12px;display:flex;align-items:center;gap:7px;font-size:13px;color:var(--mut);border-bottom:2px solid transparent}
.pp-tabs button.on{color:var(--fg);border-bottom-color:var(--acc);font-weight:600}
.pp-tabs i{font-style:normal;font-size:10.5px;font-weight:600;min-width:17px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:var(--hov);border:1px solid var(--bd);color:var(--fg)}
.pp-scroll{flex:1;min-height:0;overflow:hidden;padding:16px 24px;display:flex;flex-direction:column;gap:12px}
.pp-ss{display:flex;border:1px solid var(--bd);border-radius:8px;background:var(--side);flex:none}
.pp-ss>div{flex:1;min-width:0;padding:9px 12px;display:flex;gap:9px;align-items:flex-start;border-right:1px solid var(--bd);font-size:12.5px;line-height:1.4}
.pp-ss>div:last-child{border-right:0}
.pp-ss .ic{width:16px;height:16px;flex:none;margin-top:1px}
.pp-ss b{display:block;font-weight:600}
.pp-ss small{color:var(--mut);font-size:11.5px}
.pp-ss .pb{height:24px;flex:none;padding:0 10px;font-size:12px;margin-left:auto}
.pp-c{display:flex;gap:10px;flex:none}
.pp-c>.av{width:30px;height:30px;font-size:11px;line-height:30px;margin-top:2px}
.pp-card{flex:1;min-width:0;border:1px solid var(--bd);border-radius:8px;overflow:hidden;background:var(--bg)}
.pp-ch{display:flex;align-items:center;gap:7px;height:32px;padding:0 12px;background:var(--side);border-bottom:1px solid var(--bd);font-size:12.5px;color:var(--mut)}
.pp-ch b{color:var(--fg);font-weight:600}
.pp-ch .sp{flex:1}
.pp-role{font-size:11px;border:1px solid var(--ibd);border-radius:9px;padding:0 7px;line-height:17px;color:var(--mut)}
.pp-md{padding:10px 14px 12px;font-size:13px;line-height:1.55}
.pp-md p{margin:0 0 8px}
.pp-md h4{margin:10px 0 4px;font-size:13px;font-weight:600}
.pp-md ul{margin:0 0 4px;padding-left:20px}
.pp-md li{margin:2px 0}
.pp-md code{font:12px "SF Mono",Menlo,monospace;background:var(--hov);border-radius:4px;padding:1px 5px}
.pp-ck{display:flex;align-items:center;gap:8px;margin:3px 0}
.pp-ck i{width:14px;height:14px;border-radius:3px;border:1px solid var(--ibd);display:flex;align-items:center;justify-content:center;flex:none}
.pp-ck i.on{background:var(--acc);border-color:var(--acc)}
.pp-ck i .ic{width:10px;height:10px;color:#fff}
.pp-ev{display:flex;align-items:center;gap:10px;font-size:12.5px;color:var(--mut);padding-left:8px;flex:none;min-height:26px}
.pp-ev>.ic{width:15px;height:15px;color:var(--dim);flex:none}
.pp-ev b{color:var(--fg);font-weight:600}
.pp-ev .av{width:18px;height:18px;font-size:8px;line-height:18px}
.pp-ev .mono{font-size:11.5px;color:var(--acc)}
.pp-hunk{font:12px/18px "SF Mono",Menlo,monospace;border-bottom:1px solid var(--bd)}
.pp-hunk .hf{padding:4px 12px;font:12px system-ui;color:var(--mut);background:var(--side);border-bottom:1px solid var(--bd)}
.pp-hunk .hf b{color:var(--fg);font-weight:500}
.pp-th-c{padding:9px 12px;display:flex;gap:9px;font-size:12.5px;line-height:1.5}
.pp-th-c .av{width:22px;height:22px;font-size:9px;line-height:22px;flex:none;margin-top:1px}
.pp-th-c small{color:var(--mut);font-size:11.5px;margin-left:6px}
.pp-th-c+.pp-th-c{border-top:1px solid var(--bd)}
.pp-un{font-size:11px;border-radius:9px;padding:0 8px;line-height:17px;border:1px solid #d18616;color:#d18616}
.pp-foot{padding:7px 12px;border-top:1px solid var(--bd);background:var(--side);font-size:12px;color:var(--acc);display:flex;gap:6px;align-items:center}
.pp-foot .ic{width:12px;height:12px}
.pp-side{width:300px;flex:none;border-left:1px solid var(--bd);background:var(--bg);padding:14px 16px;display:flex;flex-direction:column;gap:14px;overflow:hidden}
.pp-side h5{margin:0 0 6px;font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600;display:flex;align-items:center}
.pp-side h5 span{margin-left:auto;text-transform:none;letter-spacing:0;font-weight:400;font-size:11.5px}
.pp-who{display:flex;align-items:center;gap:8px;height:26px;font-size:12.5px}
.pp-who .av{width:20px;height:20px;font-size:8.5px;line-height:20px}
.pp-who small{margin-left:auto;color:var(--mut);display:flex;align-items:center;gap:4px}
.pp-who small .ic{width:13px;height:13px}
.pp-lab{display:inline-flex;align-items:center;height:20px;padding:0 8px;border-radius:10px;border:1px solid;font-size:11.5px;margin:0 5px 5px 0}
.ft{width:300px;flex:none;border-right:1px solid var(--bd);background:var(--side);display:flex;flex-direction:column;overflow:hidden}
.ft-h{height:34px;flex:none;display:flex;align-items:center;gap:8px;padding:0 10px 0 12px;border-bottom:1px solid var(--bd);font-size:12px;color:var(--mut)}
.ft-h b{color:var(--fg);font-weight:600}
.ft-h .sp{flex:1}
.ft .fi.ind{padding-left:34px}
.ft .fi.dir{padding-left:12px;gap:6px;color:var(--mut)}
.ft .fi.dir .ic{width:13px;height:13px}
.ft .fi.on{background:var(--sel)}
.ft .fi.on:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.pp-cm{display:inline-flex;align-items:center;gap:3px;color:var(--acc);font-size:11px;margin-left:6px}
.pp-cm .ic{width:12px;height:12px}
.dv{flex:1;min-width:0;display:flex;flex-direction:column;overflow:hidden}
.dv .df{flex:1}
.dv .dh{height:34px}
.pp-inl{font:13px/1.5 system-ui;border-top:1px solid var(--bd);border-bottom:1px solid var(--bd);background:var(--side);padding:8px 14px 10px 80px;flex:none}
.pp-inl .pp-card{max-width:620px}
`
