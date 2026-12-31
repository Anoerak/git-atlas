// The style of the conversation page: GitHub's own, in its light and dark palettes, or the colours of the chosen look.
func pullPageCSS(dark: Bool, palette: LookPalette? = nil) -> String {
  let c = palette.map(pageColours) ?? (dark
    ? (bg: "#0d1117", box: "#0d1117", head: "#151b23", line: "#3d444d", text: "#f0f6fc", muted: "#9198a1", link: "#4493f8", code: "#656c7633", add: "#2ea04326", del: "#f8514926", ok: "#3fb950", bad: "#f85149")
    : (bg: "#ffffff", box: "#ffffff", head: "#f6f8fa", line: "#d1d9e0", text: "#1f2328", muted: "#59636e", link: "#0969da", code: "#818b981f", add: "#dafbe1", del: "#ffebe9", ok: "#3fb950", bad: "#f85149"))
  return """
  :root { color-scheme: \(dark ? "dark" : "light"); }
  * { box-sizing: border-box; }
  body { margin: 0; background: \(c.bg); color: \(c.text); font: 14px/1.5 -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }
  .wrap { max-width: 960px; margin: 0 auto; padding: 18px 22px 40px; }
  h1 { font-size: 24px; font-weight: 600; margin: 0 0 8px; line-height: 1.25; }
  h1 .num { color: \(c.muted); font-weight: 300; }
  .meta { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; color: \(c.muted); padding-bottom: 14px; border-bottom: 1px solid \(c.line); margin-bottom: 16px; }
  .meta b { color: \(c.text); font-weight: 600; }
  .state { color: #fff; font-weight: 600; font-size: 13px; padding: 4px 12px; border-radius: 2em; }
  .state.open { background: #238636; } .state.merged { background: #8957e5; } .state.closed { background: #da3633; } .state.draft { background: #6e7681; }
  code, .hunk { font: 12px ui-monospace, SFMono-Regular, Menlo, monospace; }
  .meta code { background: \(c.code); padding: 1px 6px; border-radius: 6px; color: \(c.link); }
  .labels { margin: 0 0 14px; display: flex; flex-wrap: wrap; gap: 6px; }
  .label { font-size: 12px; font-weight: 500; padding: 0 8px; border-radius: 2em; line-height: 18px; border: 1px solid rgba(128,128,128,.4); background: rgba(128,128,128,.15); }
  .label[style] { color: #fff; border-color: transparent; text-shadow: 0 0 2px rgba(0,0,0,.45); }
  .item { display: flex; gap: 12px; margin-bottom: 16px; }
  .av { width: 40px; height: 40px; border-radius: 50%; flex: none; background: \(c.head); }
  .box { flex: 1; min-width: 0; border: 1px solid \(c.line); border-radius: 6px; background: \(c.box); }
  .box.review-approved { border-color: #238636; } .box.review-changes { border-color: #da3633; }
  .boxhead { background: \(c.head); padding: 8px 14px; color: \(c.muted); border-bottom: 1px solid \(c.line); border-radius: 6px 6px 0 0; display: flex; gap: 6px; align-items: baseline; flex-wrap: wrap; }
  .boxhead b { color: \(c.text); font-weight: 600; }
  .assoc { margin-left: auto; font-size: 12px; border: 1px solid \(c.line); border-radius: 2em; padding: 0 7px; }
  .verdict-approved { color: \(c.ok); font-weight: 600; } .verdict-changes { color: \(c.bad); font-weight: 600; }
  .md { padding: 12px 14px; overflow-wrap: anywhere; }
  .md > :first-child { margin-top: 0; } .md > :last-child { margin-bottom: 0; }
  .md a { color: \(c.link); text-decoration: none; } .md a:hover { text-decoration: underline; }
  .md h1, .md h2 { border-bottom: 1px solid \(c.line); padding-bottom: .3em; } .md h1, .md h2, .md h3, .md h4 { margin: 20px 0 12px; line-height: 1.25; }
  .md code { background: \(c.code); padding: .2em .4em; border-radius: 6px; }
  .md pre { background: \(c.head); padding: 12px 14px; border-radius: 6px; overflow: auto; line-height: 1.45; } .md pre code { background: none; padding: 0; }
  .md blockquote { margin: 0; padding: 0 1em; color: \(c.muted); border-left: .25em solid \(c.line); }
  .md img { max-width: 100%; } .md table { border-collapse: collapse; } .md th, .md td { border: 1px solid \(c.line); padding: 6px 13px; }
  .md ul, .md ol { padding-left: 2em; } .md .task-list-item { list-style: none; } .md .task-list-item input { margin: 0 .3em .25em -1.4em; }
  .empty { color: \(c.muted); font-style: italic; }
  .thread { margin: 0 0 16px 52px; border: 1px solid \(c.line); border-radius: 6px; }
  .thread .path { background: \(c.head); padding: 8px 14px; border-bottom: 1px solid \(c.line); font: 12px ui-monospace, Menlo, monospace; display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .thread .acts { display: flex; gap: 16px; padding: 8px 14px; border-top: 1px solid \(c.line); font-size: 12px; }
  .foot { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; padding: 0 14px 10px; font-size: 12px; }
  .reply .foot { padding: 4px 0 0; }
  .chip { border: 1px solid \(c.line); border-radius: 2em; padding: 0 8px; line-height: 20px; color: \(c.muted); text-decoration: none; cursor: default; user-select: none; }
  .chip.mine { border-color: \(c.link); color: \(c.link); }
  .pick { display: flex; gap: 6px; align-items: center; } .pick summary { list-style: none; } .pick summary::-webkit-details-marker { display: none; }
  .pick[open] span { display: inline-flex; gap: 2px; margin-left: 6px; vertical-align: middle; } .pick span a { text-decoration: none; padding: 0 4px; font-size: 15px; }
  .tail { margin-left: auto; display: flex; gap: 14px; } .tail a { color: \(c.muted); text-decoration: none; }
  .tag { font: 12px -apple-system, sans-serif; border: 1px solid \(c.line); border-radius: 2em; padding: 0 7px; color: \(c.muted); }
  .hunk { margin: 0; padding: 0; border-bottom: 1px solid \(c.line); overflow: auto; }
  .hunk div { padding: 0 14px; white-space: pre; } .hunk .add { background: \(c.add); } .hunk .del { background: \(c.del); } .hunk .at { color: \(c.muted); background: \(c.head); }
  .reply { display: flex; gap: 10px; padding: 10px 14px; border-top: 1px solid \(c.line); } .reply:first-of-type { border-top: 0; }
  .reply .av { width: 24px; height: 24px; } .reply .body { flex: 1; min-width: 0; } .reply .who { color: \(c.muted); } .reply .who b { color: \(c.text); }
  .reply .md { padding: 4px 0 0; }
  .more { color: \(c.muted); margin: 0 0 16px 52px; }
  .merge { border: 1px solid \(c.line); border-radius: 6px; margin: 24px 0 0 52px; }
  .merge .row { display: flex; gap: 10px; align-items: baseline; padding: 12px 14px; border-top: 1px solid \(c.line); } .merge .row:first-child { border-top: 0; }
  .merge .row b { font-weight: 600; } .merge .row .sub { color: \(c.muted); }
  .dot { width: 10px; height: 10px; border-radius: 50%; display: inline-block; flex: none; }
  .ok { background: \(c.ok); } .bad { background: \(c.bad); } .wait { background: #d29922; } .none { background: #6e7681; }
  """
}

private typealias PageColours = (bg: String, box: String, head: String, line: String, text: String, muted: String, link: String,
                                 code: String, add: String, del: String, ok: String, bad: String)

private func pageColours(_ palette: LookPalette) -> PageColours {
  func hex(_ role: LookRole) -> String { String(format: "#%06x", palette.hex(role)) }
  // A line between the text and the page, nearer the page.
  let line = String(format: "#%06x", LookPalette.mix(palette.hex(.background), palette.hex(.text), 22))
  return (bg: hex(.background), box: hex(.background), head: hex(.surface), line: line, text: hex(.text), muted: hex(.muted),
          link: hex(.moved), code: hex(.muted) + "33", add: hex(.passing) + "26", del: hex(.failing) + "26", ok: hex(.passing), bad: hex(.failing))
}
