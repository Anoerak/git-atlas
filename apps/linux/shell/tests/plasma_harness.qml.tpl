import QtQuick
import QtQuick.Controls

// Loads the Plasma widget over stand-ins for the Plasma modules, draws its two representations from a sample feed and clicks what a
// user would, printing each command the widget asks for as "RUN <line>". A check that fails prints "FAIL <what>".
Item {
  id: top
  width: 520
  height: 640

  function walk(item, visit) {
    if (!item) return
    visit(item)
    var kids = item.children
    for (var i = 0; i < kids.length; i++) walk(kids[i], visit)
    if (item.contentItem && item.contentItem !== item) walk(item.contentItem, visit)
  }
  function all(root, test) {
    var out = []
    walk(root, function (item) { if (test(item)) out.push(item) })
    return out
  }
  function first(root, test, what) {
    var found = all(root, test)
    if (found.length === 0) console.log("FAIL no " + what)
    return found.length ? found[0] : null
  }
  function load(feed) {
    var comp = Qt.createComponent("file://__PKG__/contents/ui/main.qml")
    if (comp.status !== Component.Ready) { console.log("FAIL load " + comp.errorString()); Qt.quit(); return null }
    return comp.createObject(top, { preview: feed })
  }
  function text(button) { return button.text }
  // What the row menu holds, as one line, and the choosing of one entry by its label.
  function menuLine() {
    var menu = card.rowMenu
    var out = []
    for (var i = 0; i < menu.count; i++) out.push(menu.itemAt(i).text === undefined ? "-" : menu.itemAt(i).text)
    return out.join("|")
  }
  function pick(label) {
    var menu = card.rowMenu
    for (var i = 0; i < menu.count; i++) {
      if (menu.itemAt(i).text === label) { menu.itemAt(i).triggered(); menu.close(); return }
    }
    console.log("FAIL no menu entry " + label)
  }

  property var host
  property var card
  property int step: 0

  Timer {
    id: clock
    interval: 250
    repeat: true
    running: true
    onTriggered: top.next()
  }

  function next() {
    step += 1
    if (step === 1) {
      host = load(__FEED__)
      if (!host) return
      console.log("STATE mode=" + host.view.mode + " count=" + host.view.count + " tooltip=" + host.toolTipSubText)
      var compact = host.compactRepresentation.createObject(top, { host: host })
      console.log("COMPACT count=" + compact.count + " away=" + compact.away + " pill=" + compact.pill + " text=" + compact.shownText + " wide=" + (compact.implicitWidth > 100))
      card = host.fullRepresentation.createObject(top, { host: host, width: 520, height: 640 })
    } else if (step === 3) {
      // The menu of a file row, on the Changes tab that is shown first.
      var fileRow = first(card, function (i) { return i.modelData !== undefined && i.modelData.file !== undefined && i.modelData.file.group !== "staged" && i.showMenu }, "file row")
      if (fileRow) { fileRow.showMenu(); console.log("MENU file " + menuLine()); pick("Copy Path") }
      // Changes is the first tab: stage the first file that is not staged.
      var stage = first(card, function (i) { return i.text === "Stage" && i.visible && i.clicked }, "Stage button")
      if (stage) stage.clicked()
      var field = first(card, function (i) { return i.placeholderText === "Commit message" }, "commit field")
      if (field) field.text = "Fix: it's \"quoted\"\nsecond line $(not run)"
      var commit = first(card, function (i) { return i.text === "Commit" && i.clicked }, "Commit button")
      if (commit) { console.log("COMMIT enabled=" + commit.enabled); commit.clicked() }
      console.log("FIELD after=[" + (field ? field.text : "?") + "]")
    } else if (step === 4) {
      card.tab = "Inbox"
    } else if (step === 5) {
      var threadRow = first(card, function (i) { return i.modelData !== undefined && i.modelData.reason !== undefined && i.showMenu }, "thread row")
      if (threadRow) { threadRow.showMenu(); console.log("MENU thread " + menuLine()); pick("Copy Link") }
    } else if (step === 6) {
      var mute = first(card, function (i) { return i.text === "Mute" && i.visible && i.clicked }, "Mute button")
      if (mute) mute.clicked()
      var done = first(card, function (i) { return i.text === "Done" && i.visible && i.clicked }, "Done button")
      if (done) done.clicked()
      card.tab = "Pulls"
    } else if (step === 8) {
      var pull = first(card, function (i) { return i.modelData !== undefined && i.modelData.number === 778 && i.clicked }, "pull row")
      host.expanded = true
      if (pull) pull.clicked()
      console.log("EXPANDED after=" + host.expanded)
      card.tab = "Graph"
    } else if (step === 9) {
      var secondPull = first(card, function (i) { return i.modelData !== undefined && i.modelData.number === 771 && i.showMenu }, "second pull row")
      host.expanded = true
      if (secondPull) { secondPull.showMenu(); console.log("MENU pull " + menuLine()); pick("Copy Reference"); pick("Show in Git Atlas") }
      console.log("EXPANDED menu=" + host.expanded)
    } else if (step === 10) {
      var commitRow = first(card, function (i) { return i.modelData !== undefined && i.modelData.hash === "70fce41aa01" && i.clicked }, "commit row")
      if (commitRow) commitRow.clicked()
      var gone = load({ version: 1, running: false, signedIn: true, generatedAt: "2020-01-01T00:00:00Z", needs: {}, inbox: {}, pulls: [], threads: [], activities: [], repos: [] })
      console.log("AWAY mode=" + gone.view.mode)
      var away = gone.fullRepresentation.createObject(top, { host: gone, width: 520, height: 640 })
      var start = first(away, function (i) { return i.text === "Start Git Atlas" && i.clicked }, "Start button")
      if (start) start.clicked()
      var off = load(Object.assign({}, __FEED__, { widget: false }))
      console.log("HIDDEN mode=" + off.view.mode)
    } else if (step === 11) {
      var menuCommit = first(card, function (i) { return i.modelData !== undefined && i.modelData.hash === "70fce41aa01" && i.showMenu }, "commit row for the menu")
      if (menuCommit) { menuCommit.showMenu(); console.log("MENU commit " + menuLine()); pick("Copy Commit Hash") }
    } else if (step === 12) {
      // A widget with no feed to preview reads the file itself: its first read goes out on start, printed as "RUN <line>".
      var comp = Qt.createComponent("file://__PKG__/contents/ui/main.qml")
      if (comp.status !== Component.Ready) console.log("FAIL load " + comp.errorString())
      else comp.createObject(top, {})
    } else if (step === 13) {
      console.log("PLASMA_DONE")
      Qt.quit()
    }
  }
}
