import { cssVars, THEMES } from './theme.mjs'

// One rule per line on purpose: the template engine reads double braces as holes.
export function css(themeName) {
  const t = THEMES[themeName]
  const c = t.code
  return `
body{margin:0}
.win{${cssVars(t)};width:1440px;height:900px;display:flex;flex-direction:column;background:var(--bg);color:var(--fg);font:13px/1.4 -apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;overflow:hidden;position:relative}
.win *{box-sizing:border-box}
:where(.win button){font:inherit;color:inherit;background:none;border:0;padding:0;margin:0;cursor:pointer;text-align:left}
.ic{width:16px;height:16px;flex:none}
.mono{font-family:"SF Mono",Menlo,Consolas,monospace}
.tb{height:38px;flex:none;display:flex;align-items:center;gap:12px;padding:0 14px;background:var(--side);border-bottom:1px solid var(--bd)}
.dots{display:flex;gap:8px;width:70px}
.dots i{width:12px;height:12px;border-radius:50%;display:block}
.tb-t{flex:1;text-align:center;color:var(--mut);font-size:12px}
.tb-r{display:flex;gap:10px;color:var(--mut);width:110px;justify-content:flex-end}
.tb-r .on{color:var(--fg)}
.main{flex:1;display:flex;min-height:0}
.act{width:48px;flex:none;background:var(--side);border-right:1px solid var(--bd);display:flex;flex-direction:column;align-items:center;padding-top:4px;gap:2px}
.act-i{width:48px;height:46px;display:flex;align-items:center;justify-content:center;color:var(--mut);position:relative}
.act-i .ic{width:24px;height:24px}
.act-i.on{color:var(--fg)}
.act-i.on:before{content:"";position:absolute;left:0;top:11px;bottom:11px;width:2px;background:var(--fg)}
.act-i em{position:absolute;right:7px;top:6px;min-width:16px;height:16px;border-radius:8px;background:var(--acc);color:#fff;font:600 10px/16px system-ui;text-align:center;font-style:normal;padding:0 4px}
.act-sp{flex:1}
.ed{flex:1;display:flex;flex-direction:column;min-width:0;background:var(--bg)}
.tabs{height:35px;flex:none;display:flex;background:var(--side);border-bottom:1px solid var(--bd)}
.tab{height:35px;padding:0 14px;display:flex;align-items:center;gap:7px;color:var(--mut);border-right:1px solid var(--bd);font-size:13px;white-space:nowrap}
.tab.on{background:var(--bg);color:var(--fg);box-shadow:inset 0 1px 0 var(--acc)}
.tab .ic{width:15px;height:15px}
.tab small{font-size:11px;color:var(--dim)}
.crumb{height:24px;flex:none;display:flex;align-items:center;gap:6px;padding:0 14px;color:var(--mut);font-size:12px}
.df{flex:1;display:flex;flex-direction:column;min-height:0;overflow:hidden;font:12.5px/19px "SF Mono",Menlo,Consolas,monospace}
.dh{height:26px;display:flex;align-items:center;gap:8px;padding:0 14px;color:var(--mut);font:12px system-ui;border-bottom:1px solid var(--bd);background:var(--side)}
.dh b{color:var(--fg);font-weight:600}
.ln{width:44px;flex:none;text-align:right;padding-right:10px;color:var(--ln);user-select:none}
.cl{flex:1;white-space:pre;overflow:hidden;padding-right:8px;color:var(--fg)}
.dl{display:flex;flex:none}
.dl.add{background:var(--addbg)}
.dl.del{background:var(--delbg)}
.dl.add .ln{background:var(--addbg2)}
.dl.del .ln{background:var(--delbg2)}
.dl.add .cl:before{content:"+";position:absolute;margin-left:-14px;color:var(--add)}
.dl.del .cl:before{content:"-";position:absolute;margin-left:-14px;color:var(--del)}
.dl .cl{position:relative;padding-left:16px}
.fi.in{padding-left:32px}
.fi.dir{padding-left:14px}
.fold{height:22px;flex:none;display:flex;align-items:center;justify-content:center;gap:6px;color:var(--mut);font:11.5px system-ui;background:var(--side);border-block:1px solid var(--bd)}
.k{color:${c.kw}}.q{color:${c.ctl}}.s{color:${c.str}}.f{color:${c.fn}}.y{color:${c.ty}}.m{color:${c.cm}}.n{color:${c.num}}.v{color:${c.va}}.o{color:${c.cn}}
.sec{width:420px;flex:none;background:var(--side);border-left:1px solid var(--bd);display:flex;flex-direction:column;min-height:0}
.sec-t{height:35px;flex:none;display:flex;align-items:center;gap:2px;padding:0 8px;border-bottom:1px solid var(--bd)}
.sec-b{width:30px;height:28px;display:flex;align-items:center;justify-content:center;border-radius:5px;color:var(--mut);position:relative}
.sec-b.on{color:var(--fg);background:var(--hov)}
.sec-b.on:after{content:"";position:absolute;left:6px;right:6px;bottom:-4px;height:2px;background:var(--acc);border-radius:1px}
.sec-n{margin-left:8px;font-size:11px;text-transform:uppercase;letter-spacing:.06em;color:var(--mut);font-weight:600}
.sec-g{flex:1}
.at{flex:1;display:flex;flex-direction:column;min-height:0;position:relative}
.ah{height:42px;flex:none;display:flex;align-items:center;gap:6px;padding:0 10px}
.sel{height:26px;padding:0 9px;border:1px solid var(--ibd);background:var(--inp);border-radius:6px;display:inline-flex;align-items:center;gap:7px;font-size:12.5px;white-space:nowrap}
.sel .ic{width:14px;height:14px;color:var(--mut)}
.sel.f{flex:1;min-width:0}
.sel.f span{flex:1;overflow:hidden;text-overflow:ellipsis}
.ib{height:26px;min-width:26px;padding:0 6px;border-radius:6px;display:inline-flex;align-items:center;justify-content:center;gap:4px;color:var(--mut);font-size:12px}
.ib:hover{background:var(--hov);color:var(--fg)}
.ib.hl{color:var(--fg)}
.ib b{font-weight:600;color:var(--fg)}
.ib .ic{width:15px;height:15px}
.ah-sp{flex:1}
.seg{display:flex;padding:2px;border-radius:7px;background:var(--hov);gap:2px;flex:none}
.seg button{height:24px;padding:0 11px;border-radius:5px;font-size:12.5px;color:var(--mut);display:flex;align-items:center;gap:6px}
.seg button.on{background:var(--bg);color:var(--fg);box-shadow:0 1px 2px var(--shadow)}
.seg i{font-style:normal;font-size:10.5px;font-weight:600;min-width:17px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:var(--acc);color:#fff}
.sub{height:38px;flex:none;display:flex;align-items:center;gap:8px;padding:0 10px;border-bottom:1px solid var(--bd)}
.rows{flex:1;min-height:0;overflow:hidden;position:relative}
.row{display:flex;align-items:stretch;width:100%;position:relative}
.row:hover{background:var(--hov)}
.row.sel{background:var(--sel)}
.row.sel:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--selbd)}
.g{flex:none;display:block}
.rt{flex:1;min-width:0;padding:0 12px 0 2px;display:flex;flex-direction:column;justify-content:center;gap:3px}
.rt1{display:flex;align-items:center;gap:6px;min-width:0;white-space:nowrap;overflow:hidden}
.rt2{display:flex;align-items:center;gap:6px;font-size:11.5px;color:var(--mut);white-space:nowrap;overflow:hidden}
.sj{overflow:hidden;text-overflow:ellipsis;min-width:0}
.sj.w{color:var(--mut);font-style:italic}
.sj.wn{flex:none}
.mt{color:var(--mut);font-size:12px;overflow:hidden;text-overflow:ellipsis;margin-left:8px;min-width:0}
.sha{font-family:"SF Mono",Menlo,monospace;font-size:11px;color:var(--mut)}
.av{width:18px;height:18px;border-radius:50%;flex:none;color:#fff;font:700 8.5px/18px system-ui;text-align:center;letter-spacing:.02em;display:inline-block}
.bg{display:inline-flex;align-items:center;gap:4px;height:18px;padding:0 6px;border-radius:5px;font-size:11px;font-weight:600;border:1px solid;flex:none;max-width:170px;white-space:nowrap}
.bg .ic{width:11px;height:11px}
.bg span{overflow:hidden;text-overflow:ellipsis}
.bg.head{background:var(--acc);border-color:var(--acc);color:#fff}
.bg.stash{background:transparent;border-style:dashed;color:var(--mut);border-color:var(--ibd)}
.dt{flex:none;height:318px;display:flex;flex-direction:column;border-top:1px solid var(--bd);background:var(--bg);min-height:0}
.grip{height:9px;flex:none;display:flex;align-items:center;justify-content:center}
.grip i{width:34px;height:3px;border-radius:2px;background:var(--ibd);display:block}
.dt-b{padding:2px 14px 8px}
.dt-s{font-size:14px;font-weight:600;line-height:1.35}
.dt-m{margin-top:6px;color:var(--mut);font-size:12.5px;line-height:1.5;display:-webkit-box;-webkit-line-clamp:4;-webkit-box-orient:vertical;overflow:hidden}
.dt-a{display:flex;align-items:center;gap:8px;margin-top:10px;font-size:12px;color:var(--mut);flex-wrap:wrap}
.dt-a b{color:var(--fg);font-weight:600}
.chip{display:inline-flex;align-items:center;gap:5px;height:20px;padding:0 7px;border-radius:5px;background:var(--hov);font-size:11px;color:var(--fg);border:1px solid var(--bd)}
.chip .ic{width:12px;height:12px;color:var(--mut)}
.fh{height:30px;flex:none;display:flex;align-items:center;gap:8px;padding:0 10px 0 14px;border-top:1px solid var(--bd);font-size:12px;color:var(--mut)}
.fh b{color:var(--fg);font-weight:600;font-size:12px}
.fh .sp{flex:1}
.fl{flex:1;min-height:0;overflow:hidden;padding-bottom:4px}
.fi{display:flex;align-items:center;gap:8px;height:25px;padding:0 12px 0 14px;width:100%;position:relative}
.fi:hover,.fi.on{background:var(--hov)}
.fi.on{background:var(--sel)}
.st{width:14px;flex:none;text-align:center;font:700 11px/1 "SF Mono",Menlo,monospace}
.st.M{color:var(--mod)}.st.A,.st.U{color:var(--add)}.st.D{color:var(--del)}.st.R{color:#58a6ff}
.fn{font-size:12.5px;white-space:nowrap}
.fd{font-size:11.5px;color:var(--dim);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;min-width:0;flex:1}
.fn.D{text-decoration:line-through;color:var(--mut)}
.num{margin-left:auto;font:11px "SF Mono",Menlo,monospace;display:flex;gap:6px;flex:none}
.num .a{color:var(--add)}.num .d{color:var(--del)}
.bar{display:flex;gap:1.5px;flex:none}
.bar i{width:5px;height:9px;border-radius:1px;display:block;background:var(--ibd)}
.bar i.a{background:var(--add)}.bar i.d{background:var(--del)}
.sb{height:22px;flex:none;display:flex;align-items:center;gap:14px;padding:0 10px;background:var(--side);border-top:1px solid var(--bd);font-size:12px}
.sb span{display:flex;align-items:center;gap:5px}
.sb .ic{width:13px;height:13px}
.sb .gap{flex:1}
.sb .hi{background:var(--acc);color:#fff;height:22px;padding:0 9px;margin-left:-4px}
.hdr{display:flex;align-items:center;gap:6px;height:28px;padding:0 10px 0 8px;font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.05em;color:var(--mut);width:100%}
.hdr .ic{width:13px;height:13px}
.hdr i{font-style:normal;min-width:18px;height:16px;line-height:16px;text-align:center;border-radius:8px;background:var(--hov);color:var(--fg);font-size:10.5px;letter-spacing:0;padding:0 5px;border:1px solid var(--bd)}
.hdr .sp{flex:1}
.hdr .ib{height:22px;min-width:22px;text-transform:none;letter-spacing:0}
.cm{padding:6px 10px 10px;display:flex;flex-direction:column;gap:8px}
.ta{border:1px solid var(--ibd);background:var(--inp);border-radius:7px;padding:8px 10px;min-height:74px;font-size:12.5px;line-height:1.5}
.ta small{display:block;color:var(--dim);font-size:11px;margin-top:6px}
.cmr{display:flex;gap:6px}
.pb{height:30px;flex:1;border-radius:6px;background:var(--btn);color:#fff!important;display:flex;align-items:center;justify-content:center;gap:7px;font-weight:600;font-size:12.5px}
.pb.s{background:var(--hov);color:var(--fg)!important;border:1px solid var(--ibd);flex:none;padding:0 12px;font-weight:500}
.pb .ic{width:14px;height:14px}
.ck{display:flex;align-items:center;gap:7px;font-size:12px;color:var(--mut)}
.ck i{width:14px;height:14px;border:1px solid var(--ibd);border-radius:3px;background:var(--inp);display:block}
.cmp{padding:10px;display:flex;flex-direction:column;gap:8px}
.pk{display:flex;align-items:center;gap:8px}
.pk .sel{flex:1;min-width:0;height:34px;padding:0 10px}
.pk .sel .l{font-size:10px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);display:block;line-height:1}
.pk .sel .v{font-weight:600;display:block;overflow:hidden;text-overflow:ellipsis;line-height:1.3}
.pk .sel .tx{flex:1;min-width:0}
.sm{display:flex;gap:8px;flex-wrap:wrap}
.card{flex:1;min-width:110px;border:1px solid var(--bd);border-radius:8px;padding:8px 10px;background:var(--bg)}
.card b{font-size:18px;font-weight:600;display:block;line-height:1.2}
.card span{font-size:11.5px;color:var(--mut)}
.card .u{color:var(--add)}.card .dn{color:var(--del)}
.cr{display:flex;align-items:center;gap:8px;height:28px;padding:0 12px 0 14px;width:100%}
.cr:hover{background:var(--hov)}
.cr .sj{flex:1;white-space:nowrap}
.cr small{color:var(--mut);font-size:11.5px;flex:none}
.cd{width:7px;height:7px;border-radius:50%;flex:none;display:block}
.tools{height:44px;flex:none;display:flex;align-items:center;gap:8px;padding:0 12px;border-bottom:1px solid var(--bd);background:var(--bg)}
.inp{height:28px;border:1px solid var(--ibd);background:var(--inp);border-radius:6px;display:flex;align-items:center;gap:8px;padding:0 9px;color:var(--mut);font-size:12.5px;width:290px}
.inp kbd{margin-left:auto;font:11px system-ui;color:var(--dim);border:1px solid var(--ibd);border-radius:4px;padding:0 5px}
.vr{width:1px;height:20px;background:var(--bd);flex:none}
.body{flex:1;display:flex;min-height:0}
.nav{width:236px;flex:none;border-right:1px solid var(--bd);background:var(--side);overflow:hidden;padding-top:4px}
.nv{display:flex;align-items:center;gap:7px;height:25px;padding:0 10px 0 22px;width:100%;font-size:12.5px;position:relative}
.nv:hover{background:var(--hov)}
.nv .ic{width:14px;height:14px;color:var(--mut)}
.nv.cur{font-weight:600}
.nv.cur .ic{color:var(--acc)}
.nv span.t{flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.nv.sub2{padding-left:38px}
.ab{font-size:10.5px;font-weight:600;color:var(--mut);display:flex;gap:5px}
.ab .u{color:var(--add)}.ab .dn{color:var(--mod)}
.nv .ic.eye{opacity:.0}
.nv:hover .ic.eye{opacity:1}
.tbl{flex:1;min-width:0;display:flex;flex-direction:column}
.th{height:28px;flex:none;display:flex;align-items:center;border-bottom:1px solid var(--bd);font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);font-weight:600;background:var(--bg)}
.col-a{width:118px;flex:none;display:flex;align-items:center;gap:7px;font-size:12.5px;white-space:nowrap;overflow:hidden;padding-right:8px}
.col-d{width:92px;flex:none;color:var(--mut);font-size:12.5px;white-space:nowrap}
.col-h{width:68px;flex:none;padding-right:12px}
.th .col-a,.th .col-d,.th .col-h{font-size:10.5px}
.dpn{width:360px;flex:none;border-left:1px solid var(--bd);display:flex;flex-direction:column;min-height:0;background:var(--bg)}
.dpn .dt{height:auto;flex:none;border-top:0}
.menu{position:absolute;z-index:5;width:292px;background:var(--menu);border:1px solid var(--menubd);border-radius:8px;padding:5px;box-shadow:0 10px 30px var(--shadow);font-size:13px}
.mi{display:flex;align-items:center;height:26px;padding:0 10px;border-radius:5px;gap:8px;white-space:nowrap}
.mi.hv{background:var(--menuhov);color:#fff}
.mi kbd{margin-left:auto;font:11.5px system-ui;color:var(--mut)}
.mi.hv kbd{color:#fff}
.mi .ic{width:13px;height:13px;margin-left:auto}
.mi.dg{color:var(--del)}
.ms{height:1px;background:var(--menubd);margin:5px 6px}
.mh{font-size:10.5px;text-transform:uppercase;letter-spacing:.06em;color:var(--dim);padding:4px 10px 3px;font-weight:600}
`
}
