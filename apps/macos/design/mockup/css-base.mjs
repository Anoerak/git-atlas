// Desktop, menu bar, notch shell and the small parts every board shares.
// One rule per line on purpose: the template engine reads double braces as holes.
export const BASE = `
body{margin:0;background:#000}
.board{position:relative;width:1440px;height:900px;overflow:hidden;background:#0c0e12}
.board *{box-sizing:border-box}
.scene{position:relative;overflow:hidden;width:1440px;font:13px/1.35 -apple-system,BlinkMacSystemFont,"SF Pro Text","Helvetica Neue",system-ui,sans-serif;color:#ececf0;background:radial-gradient(900px 520px at 22% 18%,#33445f 0%,rgba(51,68,95,0) 70%),radial-gradient(800px 600px at 85% 90%,#2a2440 0%,rgba(42,36,64,0) 70%),#141821}
.scene+.scene{border-top:2px solid #0c0e12}
.scene :where(button){font:inherit;color:inherit;background:none;border:0;padding:0;margin:0;cursor:pointer;text-align:left}
.ic{width:16px;height:16px;flex:none}
.mono{font-family:"SF Mono",ui-monospace,Menlo,monospace}
.tx2{color:rgba(255,255,255,.62)}
.tx3{color:rgba(255,255,255,.4)}
.sp{flex:1}
.mb{position:absolute;left:0;top:0;right:0;height:39px;background:rgba(8,8,10,.64);display:flex;align-items:center;padding:0 16px;gap:18px;font-size:13px;color:#f2f2f4}
.mb b{font-weight:600}
.mb .ic{width:15px;height:15px}
.mb .sx{display:flex;align-items:center;gap:6px}
.mb .gap{flex:1}
.mb .me{display:flex;align-items:center;gap:5px;height:24px;padding:0 7px;border-radius:6px}
.mb .me.on{background:rgba(255,255,255,.18)}
.mb .dotc{width:7px;height:7px;border-radius:50%;background:#f2777a}
.hw{position:absolute;top:0;left:610px;width:220px;height:38px;background:#000;border-radius:0 0 11px 11px}
.nt{position:absolute;top:0;z-index:5;filter:drop-shadow(0 16px 26px rgba(0,0,0,.5))}
.nt.flat{filter:none}
.nt svg.bgx{position:absolute;left:0;top:0;display:block}
.nt .in{position:absolute;top:0;bottom:0;color:#fff;font-size:12.5px;line-height:1.3}
.nt .hd{height:38px;display:flex;align-items:center}
.nt .fl{display:flex;align-items:center;gap:8px;padding:0 4px}
.nt .fl.r{justify-content:flex-end}
.nt .cam{flex:none;width:220px}
.nb{height:26px;min-width:26px;padding:0 6px;border-radius:7px;display:inline-flex;align-items:center;justify-content:center;gap:4px;color:rgba(255,255,255,.66);font-size:11.5px}
.nb.on{background:rgba(255,255,255,.14);color:#fff}
.nb b{font-weight:600;color:#fff}
.nb .ic{width:15px;height:15px}
.stl{height:26px;display:flex;align-items:center;gap:8px;padding:0 6px;font-size:12px;color:rgba(255,255,255,.62);white-space:nowrap;overflow:hidden}
.stl b{color:#fff;font-weight:600}
.stl i{width:3px;height:3px;border-radius:50%;background:rgba(255,255,255,.3);display:block;flex:none}
.sg{display:inline-flex;padding:2px;border-radius:8px;background:rgba(255,255,255,.1);gap:2px}
.sg button{height:24px;padding:0 11px;border-radius:6px;font-size:12px;color:rgba(255,255,255,.66);display:flex;align-items:center;gap:6px}
.sg button.on{background:rgba(255,255,255,.2);color:#fff;box-shadow:0 1px 2px rgba(0,0,0,.4)}
.sg i{font-style:normal;font-size:10.5px;font-weight:600;min-width:17px;height:16px;line-height:16px;border-radius:8px;text-align:center;background:#0a84ff;color:#fff;padding:0 4px}
.sg i.w{background:#e2a53a;color:#1a1200}
.sg i.r{background:#f2777a;color:#1a0000}
.av{width:18px;height:18px;border-radius:50%;flex:none;color:#fff;font:700 8.5px/18px system-ui;text-align:center;letter-spacing:.02em;display:inline-block}
.bgx2{display:inline-flex;align-items:center;gap:4px;height:18px;padding:0 6px;border-radius:5px;font-size:11px;font-weight:600;border:1px solid;flex:none;white-space:nowrap}
.bgx2 .ic{width:11px;height:11px}
.c-draft{color:#9a9aa6}
.c-waiting{color:#e2a53a}
.c-changes{color:#f0883e}
.c-approved{color:#81b88b}
.c-open{color:#4da3ff}
.k-failing{color:#f2777a}
.k-running{color:#e2a53a}
.k-passing{color:#81b88b}
.k-none{color:#8e8e93}
.k-ok{color:#81b88b}
.k-fail{color:#f2777a}
.k-run{color:#e2a53a}
.k-queued{color:#8e8e93}
.bt{height:26px;padding:0 11px;border-radius:7px;background:rgba(255,255,255,.14);color:#fff;font-size:12px;display:inline-flex;align-items:center;gap:6px;white-space:nowrap}
.bt.pri{background:#0a84ff}
.bt.dng{color:#ff8a80}
.bt.off{opacity:.4}
.bt .ic{width:13px;height:13px}
.cap{position:absolute;color:rgba(255,255,255,.85);font-size:12px;line-height:1.35;display:flex;gap:8px;align-items:flex-start;max-width:290px}
.cap i{flex:none;width:20px;height:20px;border-radius:50%;background:#0a84ff;color:#fff;font:700 11px/20px system-ui;text-align:center;font-style:normal}
.cap span{padding-top:1px}
.cap b{color:#fff}
.note{position:absolute;color:rgba(255,255,255,.55);font-size:11.5px;line-height:1.4}
.ttl{position:absolute;left:36px;top:60px;color:#fff;font-size:20px;font-weight:600;letter-spacing:-.01em}
.sub2{position:absolute;left:36px;color:rgba(255,255,255,.6);font-size:13px}
`
