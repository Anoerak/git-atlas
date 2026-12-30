// The demo card: the card of the Linux widgets, drawn in a page. What it says comes from the logic of the widgets themselves (Model.js, the
// file the Omarchy, Plasma and GNOME widgets share) and from the made-up feed of their tests; this file only draws it. Nothing is sent
// anywhere: a button that would ask the app to do something says so in a note instead.

const LANES = ["#7aa2f7", "#7aa2f7", "#9ece6a", "#e0af68", "#c099ff", "#7dcfff"]
const LANE = 11
const KEYS = {
  Graph: "\u2191\u2193 move \u00b7 Return open in Git Atlas \u00b7 . menu \u00b7 h l tabs \u00b7 r repository",
  Changes: "\u2191\u2193 move \u00b7 Space stage \u00b7 a all \u00b7 c commit \u00b7 Return open \u00b7 . menu \u00b7 h l tabs",
  Pulls: "\u2191\u2193 move \u00b7 Return open \u00b7 . menu \u00b7 h l tabs",
  Inbox: "\u2191\u2193 move \u00b7 Return open \u00b7 d done \u00b7 m mute \u00b7 . menu \u00b7 h l tabs",
}

// A file of the widgets is plain JavaScript with the line of QML that says it is a library on top; here it runs as a function.
async function load(url, wanted) {
  const text = (await (await fetch(url)).text()).replace(/^\.pragma library\n/, "")
  return new Function("module", `${text}\n;return ${wanted}`)({ exports: {} })
}

const el = (tag, props = {}, ...children) => {
  const node = document.createElement(tag)
  for (const [key, value] of Object.entries(props)) {
    if (key === "class") node.className = value
    else if (key === "title") { if (value) node.title = value }
    else if (key.startsWith("on")) node.addEventListener(key.slice(2), value)
    else if (value !== undefined && value !== false) node.setAttribute(key, value === true ? "" : value)
  }
  for (const child of children.flat()) if (child !== null && child !== undefined && child !== false) node.append(child)
  return node
}

const svg = (Icons, name, size = 14) => {
  const root = document.createElementNS("http://www.w3.org/2000/svg", "svg")
  root.setAttribute("viewBox", "0 0 24 24")
  root.setAttribute("width", size)
  root.setAttribute("height", size)
  root.setAttribute("class", "icon")
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path")
  path.setAttribute("d", Icons.path(name))
  root.append(path)
  return root
}

async function main() {
  const [Model, Icons] = await Promise.all([load("model.js", "exported"), load("icons.js", "module.exports")])
  const text = await (await fetch("feed.json")).text()
  const feed = Model.parseFeed(text)
  // The clock of the demo is the moment the feed was made, so that "3 min ago" stays what it says.
  const now = Date.parse(feed.generatedAt) || Date.now()
  const root = document.getElementById("card")
  const asked = new URLSearchParams(location.search).get("tab")
  const state = { tab: Model.TABS.includes(asked) ? asked : "Graph", repoPath: "", cursor: { Graph: 0, Changes: 0, Pulls: 0, Inbox: 0 }, options: false, note: "" }
  let noteTimer = 0

  const repo = () => Model.pickRepo(feed, state.repoPath)
  const say = (words) => {
    state.note = words
    clearTimeout(noteTimer)
    noteTimer = setTimeout(() => { state.note = ""; draw() }, 3500)
    draw()
  }
  const asks = (what) => () => say(`In the app this asks Git Atlas to ${what}. The demo only draws the card.`)
  const tone = (name) => ({ alert: "alert", running: "running", success: "ok" }[name] || "accent")

  function chip(content, onClick, { strong = false, tint = "", title = "", icon = "" } = {}) {
    const node = el("button", { class: `chip${strong ? " strong" : ""}${tint ? ` ${tint}` : ""}`, type: "button", title, onclick: onClick }, icon ? svg(Icons, icon) : null, content)
    return node
  }

  // Staging in the demo only moves a file between the groups of this page.
  const move = (file, staged) => { file.group = staged ? "staged" : (file.status === "A" ? "untracked" : "changed"); draw() }
  const changeRows = () => Model.groupedFiles(repo()).flatMap((group) => group.rows)

  function files() {
    const node = el("div", { class: "list" })
    const groups = Model.groupedFiles(repo())
    if (groups.length === 0) return el("p", { class: "empty" }, Model.tr("Nothing changed"))
    let at = 0
    for (const group of groups) {
      node.append(el("div", { class: "heading" }, el("b", {}, group.label.toUpperCase()), el("span", { class: "faint" }, String(group.rows.length)), el("i"),
        group.key === "conflicted" ? null : chip(group.key === "staged" ? Model.tr("Unstage all") : Model.tr("Stage all"), () => { for (const file of group.rows) move(file, group.key !== "staged") })))
      for (const file of group.rows) {
        const index = at++
        const colour = file.group === "conflicted" || file.status === "D" ? "alert" : file.status === "A" || file.status === "?" ? "ok" : "running"
        node.append(el("div", { class: `row${state.cursor.Changes === index ? " cursor" : ""}`, onclick: () => { state.cursor.Changes = index; draw() } },
          el("b", { class: colour }, file.status), el("span", { class: "grow cut" }, file.path),
          file.additions > 0 ? el("span", { class: "ok small" }, `+${file.additions}`) : null,
          file.deletions > 0 ? el("span", { class: "alert small" }, `\u2212${file.deletions}`) : null,
          chip(file.group === "staged" ? Model.tr("Unstage") : Model.tr("Stage"), (event) => { event.stopPropagation(); move(file, file.group !== "staged") })))
      }
    }
    return node
  }

  function lanes(commit, columns) {
    const width = columns * LANE + 10
    const canvas = el("canvas", { class: "lanes" })
    const ratio = window.devicePixelRatio || 1
    const height = 28
    canvas.width = width * ratio
    canvas.height = height * ratio
    canvas.style.width = `${width}px`
    canvas.style.height = `${height}px`
    const ctx = canvas.getContext("2d")
    ctx.scale(ratio, ratio)
    const mid = height / 2
    const x = (column) => 5 + Math.min(column, 5) * LANE + LANE / 2
    const tint = (color) => LANES[Math.abs(color) % LANES.length]
    const node = x(commit.column)
    ctx.lineWidth = 1.5
    ctx.lineCap = "round"
    for (const seg of commit.lanes) {
      const a = x(seg.from), b = x(seg.to)
      ctx.strokeStyle = tint(seg.color)
      ctx.setLineDash(seg.dashed ? [3, 3] : [])
      ctx.beginPath()
      if (seg.kind === 0) { ctx.moveTo(a, 0); ctx.lineTo(a, height) }
      else if (seg.kind === 1) { ctx.moveTo(a, 0); if (a === b) ctx.lineTo(a, mid); else ctx.bezierCurveTo(a, mid, node, 0, node, mid) }
      else { ctx.moveTo(a, mid); if (a === b) ctx.lineTo(a, height); else ctx.bezierCurveTo(a, height, b, mid, b, height) }
      ctx.stroke()
    }
    ctx.setLineDash([])
    ctx.beginPath()
    ctx.arc(node, mid, commit.merge ? 3.5 : 4, 0, Math.PI * 2)
    if (commit.merge) { ctx.fillStyle = "#14151e"; ctx.fill(); ctx.lineWidth = 2; ctx.strokeStyle = tint(commit.color); ctx.stroke() }
    else { ctx.fillStyle = tint(commit.color); ctx.fill() }
    return canvas
  }

  function graph() {
    const current = repo()
    if (!current) return el("p", { class: "empty" }, Model.tr("No repository is open in Git Atlas"))
    if (current.commits.length === 0) return el("p", { class: "empty" }, Model.tr("No commits yet"))
    let most = 0
    for (const commit of current.commits) {
      most = Math.max(most, commit.column)
      for (const seg of commit.lanes) most = Math.max(most, seg.from, seg.to)
    }
    const columns = Math.min(most, 5) + 1
    const node = el("div", { class: "list" })
    current.commits.forEach((commit, index) => {
      const tips = Model.commitTips ? Model.commitTips(commit, now) : { subject: commit.subject, meta: commit.author }
      node.append(el("div", { class: `row${state.cursor.Graph === index ? " cursor" : ""}`, onclick: () => { state.cursor.Graph = index; draw() } },
        lanes(commit, columns),
        commit.refs.length ? el("span", { class: "tag cut", title: commit.refs[0] }, commit.refs[0]) : null,
        commit.refs.length > 1 ? el("span", { class: "tag dim", title: commit.refs.slice(1).join("\n") }, `+${commit.refs.length - 1}`) : null,
        el("span", { class: "grow cut", title: tips.subject }, commit.subject),
        el("span", { class: "faint nowrap", title: tips.meta }, commit.author + (commit.time > 0 ? ` \u00b7 ${Model.ago(Math.max(0, (now - commit.time * 1000) / 1000))}` : ""))))
    })
    return node
  }

  function pulls() {
    if (feed.pulls.length === 0) return el("p", { class: "empty" }, feed.signedIn ? Model.tr("No pull requests need you") : Model.tr("Sign in to GitHub in Git Atlas"))
    const node = el("div", { class: "list" })
    feed.pulls.forEach((pull, index) => {
      const tips = Model.pullTips(pull, now)
      const icon = Model.checksIcon(pull.checks)
      node.append(el("div", { class: `row${state.cursor.Pulls === index ? " cursor" : ""}`, onclick: () => { state.cursor.Pulls = index; draw() } },
        el("span", { class: `state ${icon === "failed" ? "alert" : icon === "passed" ? "ok" : "faint"}`, title: tips.checks }, svg(Icons, icon, 13)),
        el("span", { title: tips.number }, `#${pull.number}`), el("span", { class: "grow cut", title: tips.title }, pull.title),
        el("span", { class: "faint nowrap", title: tips.meta }, `${pull.repo.split("/").pop()} \u00b7 ${pull.author}`)))
    })
    return node
  }

  function inbox() {
    if (feed.threads.length === 0) return el("p", { class: "empty" }, feed.signedIn ? Model.tr("Nothing unread") : Model.tr("Sign in to GitHub in Git Atlas"))
    const node = el("div", { class: "list" })
    feed.threads.forEach((thread, index) => {
      const tips = Model.threadTips(thread, now)
      node.append(el("div", { class: `row two${state.cursor.Inbox === index ? " cursor" : ""}`, onclick: () => { state.cursor.Inbox = index; draw() } },
        el("span", { class: `dot${thread.unread ? " on" : ""}`, title: tips.dot }),
        el("span", { class: "grow" }, el("span", { class: `cut stack${thread.unread ? " bold" : ""}`, title: tips.title }, thread.title),
          el("span", { class: "faint cut stack small", title: tips.meta }, `${thread.repo} \u00b7 ${thread.reason.replace(/_/g, " ")}`)),
        chip(Model.tr("Done"), (event) => { event.stopPropagation(); asks("mark this thread as done")() }, { icon: "check" }),
        chip(Model.tr("Mute"), (event) => { event.stopPropagation(); asks("mute this thread")() }, { icon: "mute" })))
    })
    return node
  }

  function operation(view) {
    const tint = view.stuck ? "alert" : "running"
    const steps = view.segments.length
      ? el("div", { class: "steps" }, view.segments.map((s) => el("i", { class: s })))
      : view.total > 1 ? el("div", { class: "bar" }, el("i", { class: "ok", style: `width:${Math.round(view.fraction * 100)}%` })) : null
    return el("section", { class: "block" },
      el("div", { class: `blockhead ${tint}` }, svg(Icons, "operation"), el("b", {}, view.title)), steps,
      view.stoppedHash ? el("div", { class: "line" }, el("span", { class: "dimtext" }, Model.tr("Stopped at")), el("code", {}, view.stoppedHash), el("span", { class: "dimtext cut" }, view.stoppedSubject)) : null,
      el("p", { class: "dimtext" }, view.detail),
      view.files.map((file) => el("div", { class: "line" }, el("span", { class: "u" }, "U"), el("b", {}, file.name), el("span", { class: "faint cut" }, file.dir))),
      view.more > 0 ? el("p", { class: "faint small" }, Model.tr("and {count} more", { count: view.more })) : null,
      el("div", { class: "actions" }, el("i"),
        el("button", { class: `chip strong ok`, type: "button", disabled: !view.canContinue, title: view.canContinue ? "" : Model.tr("Resolve the files in conflict first"), onclick: asks(`continue the ${view.kind}`) }, Model.tr("Continue")),
        chip(Model.tr("Abort {kind}", { kind: view.kind }), asks(`ask before it aborts the ${view.kind}`), { strong: true, tint: "alert" })))
  }

  function lead(view) {
    const total = view.bar.reduce((sum, part) => sum + part.n, 0)
    return el("section", { class: "block", onclick: asks("show it") },
      el("div", { class: `blockhead ${tone(view.tint)}` }, svg(Icons, view.icon), el("b", {}, view.title)),
      view.lines.map((line, index) => el("p", { class: index === 0 ? "" : "dimtext" }, line)),
      view.bar.length ? el("div", { class: "bar split" }, view.bar.filter((part) => part.n > 0 && total > 0).map((part) => el("i", { class: tone(part.tint), style: `flex:${part.n}` }))) : null,
      view.words ? el("p", { class: "faint small" }, view.words) : null)
  }

  function draw() {
    const current = repo()
    const operationView = Model.operationView(feed, current)
    const pills = feed.activities.filter((item) => !(item.kind === "operation" && operationView && current && item.repoPath === current.path))
    const leadView = Model.leadView(pills)
    const several = feed.repos.length > 1
    const next = () => {
      const at = Math.max(0, feed.repos.findIndex((candidate) => current && candidate.path === current.path))
      state.repoPath = feed.repos[(at + 1) % feed.repos.length].path
      draw()
    }
    const options = [[Model.tr("Settings"), "open the settings"], [Model.tr("Open Repository\u2026"), "open a repository"], [Model.tr("Open Git Atlas"), "bring the app to the front"], [Model.tr("Quit Git Atlas"), "quit"]]
    const body = state.tab === "Graph" ? graph() : state.tab === "Changes" ? files() : state.tab === "Pulls" ? pulls() : inbox()
    const parts = [
      el("div", { class: "head" }, chip(current ? current.name + (current.branch ? ` \u00b7 ${current.branch}` : "") : "Git Atlas", next, { icon: "app", tint: "accent", title: several ? Model.tr("Show the next repository (r)") : "" }),
        several ? el("span", { class: "faint small" }, Model.tr("{count} repositories \u00b7 r switches", { count: feed.repos.length })) : null, el("i"),
        chip("", () => { state.options = !state.options; draw() }, { icon: "more", strong: state.options, title: Model.tr("Options") })),
      state.options ? el("div", { class: "options" }, options.map(([label, what]) => chip(label, () => { state.options = false; asks(what)() }))) : null,
      el("p", { class: "status" }, Model.statusLine(state.tab, feed, current, now)),
      pills.map((item) => el("div", { class: `pill ${item.tint === "alert" ? "alertline" : ""}`, title: Model.activityTips(item).text, onclick: asks("show it") },
        el("span", { class: tone(item.tint) }, svg(Icons, item.icon)), item.count ? el("b", { class: tone(item.tint) }, item.count) : null,
        el("span", { class: "cut" }, item.title + (item.subtitle ? ` \u00b7 ${item.subtitle}` : "")))),
      operationView ? operation(operationView) : null,
      leadView ? lead(leadView) : null,
      el("nav", { class: "tabs", role: "tablist" }, Model.TABS.map((name) => {
        const badge = Model.badge(feed, name, current)
        return el("button", { class: `tab${state.tab === name ? " on" : ""}`, role: "tab", "aria-selected": String(state.tab === name), type: "button", onclick: () => { state.tab = name; draw() } },
          Model.tabLabel(name), badge > 0 ? el("span", { class: "badge" }, String(badge)) : null)
      })),
      el("div", { class: "body" }, body,
        state.tab === "Changes" ? el("div", { class: "commit" }, el("input", { placeholder: Model.tr("Commit message"), "aria-label": Model.tr("Commit message") }),
          el("button", { class: "chip strong accent", type: "button", onclick: asks("commit the staged files") }, Model.tr("Commit"))) : null),
      el("p", { class: "keys" }, KEYS[state.tab]),
      state.note ? el("div", { class: "toast", role: "status" }, state.note) : null,
    ]
    // The card is drawn again at every change: the control the keyboard was on is found again by its place, so that it is not lost.
    const controls = () => [...root.querySelectorAll("button, input")]
    const held = controls().indexOf(document.activeElement)
    // replaceChildren would write a null or an array out as text.
    root.replaceChildren(...parts.flat().filter((part) => part !== null && part !== undefined && part !== false))
    if (held >= 0) { const again = controls()[held]; if (again) again.focus() }
  }

  // The keys of the card, as in the widgets.
  document.addEventListener("keydown", (event) => {
    if (event.target instanceof HTMLInputElement || event.ctrlKey || event.altKey || event.metaKey) return
    const count = () => ({ Graph: (repo() ? repo().commits.length : 0), Changes: Model.groupedFiles(repo()).reduce((n, g) => n + g.rows.length, 0), Pulls: feed.pulls.length, Inbox: feed.threads.length })[state.tab]
    const cycle = (step) => { state.tab = Model.TABS[(Model.TABS.indexOf(state.tab) + step + Model.TABS.length) % Model.TABS.length]; draw() }
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      state.cursor[state.tab] = Math.max(0, Math.min(count() - 1, state.cursor[state.tab] + (event.key === "ArrowDown" ? 1 : -1)))
      draw()
    } else if (event.key === "ArrowRight" || event.key === "l") cycle(1)
    else if (event.key === "ArrowLeft" || event.key === "h") cycle(-1)
    else if (event.key >= "1" && event.key <= "4") { state.tab = Model.TABS[Number(event.key) - 1]; draw() }
    else if (event.key === "r" && feed.repos.length > 1) {
      const at = Math.max(0, feed.repos.findIndex((candidate) => repo() && candidate.path === repo().path))
      state.repoPath = feed.repos[(at + 1) % feed.repos.length].path
      draw()
    } else if (event.target instanceof HTMLButtonElement && (event.key === " " || event.key === "Enter")) return
    else if (event.key === " " && state.tab === "Changes") {
      const file = changeRows()[state.cursor.Changes]
      if (file && file.group !== "conflicted") move(file, file.group !== "staged")
    } else if (event.key === "a" && state.tab === "Changes") {
      for (const file of changeRows()) if (file.group !== "staged" && file.group !== "conflicted") move(file, true)
    } else if (event.key === "c" && state.tab === "Changes") document.querySelector(".commit input").focus()
    else if (event.key === "Enter") asks("open it in the app")()
    else if (event.key === "." || event.key === "ContextMenu") asks("open the menu of the row")()
    else if (event.key === "d" && state.tab === "Inbox") asks("mark this thread as done")()
    else if (event.key === "m" && state.tab === "Inbox") asks("mute this thread")()
    else if (event.key === "Escape" && (state.options || state.note)) { state.options = false; state.note = ""; draw() }
    else return
    event.preventDefault()
  })

  draw()
}

main().catch((error) => {
  document.getElementById("card").textContent = `The demo could not start: ${error.message}`
})
