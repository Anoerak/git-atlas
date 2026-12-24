import QtQuick
import Quickshell
import qs.Commons as Commons
import "__PLUGIN__/Model.js" as Model

ShellRoot {
  id: root
  property int step: 0
  property var feed: __FEED__
  property var parsed: Model.parseFeed(JSON.stringify(feed))
  property var card: null
  property var sent: []
  property int dismissed: 0
  property int failed: 0

  FloatingWindow {
    implicitWidth: 640
    implicitHeight: 540
    color: Commons.Color.background
    Item { id: host; anchors.fill: parent }
  }

  function make(props) {
    if (card) card.destroy()
    var component = Qt.createComponent("file://__PLUGIN__/Card.qml")
    if (component.status !== Component.Ready) { console.log("PREVIEW_ERROR " + component.errorString()); return }
    card = component.createObject(host, props)
    card.width = 600; card.height = 500
    card.run.connect(function(argv) { root.sent.push(JSON.stringify(argv)) })
    card.dismissed.connect(function() { root.dismissed++ })
    sent = []; dismissed = 0
  }
  function check(name, got, want) {
    var ok = JSON.stringify(got) === JSON.stringify(want)
    if (!ok) failed++
    console.log("CHECK " + (ok ? "ok   " : "FAIL ") + name + (ok ? "" : "\n   got  " + JSON.stringify(got) + "\n   want " + JSON.stringify(want)))
  }
  function cmd(argv) { return JSON.stringify(argv) }

  function run() {
    var path = "/work/harbor"
    var M = Model

    make({ feed: parsed, live: true, tab: "Changes" })
    card.textKey("s", 0)
    check("s stages the file under the cursor (a conflicted one)", sent, [cmd(M.stageArgs(path, "src/client.rs", true))])
    sent = []; card.moveRequested(0, 1); card.textKey("s", 0)
    check("down then s unstages a staged file", sent, [cmd(M.stageArgs(path, "src/budget.rs", false))])
    sent = []; card.activateRequested(0)
    check("Space toggles too", sent, [cmd(M.stageArgs(path, "src/budget.rs", false))])
    sent = []; card.textKey("a", 0); card.textKey("A", 0)
    check("a stages all, A unstages all", sent, [cmd(M.stageArgs(path, "", true)), cmd(M.stageArgs(path, "", false))])
    sent = []; card.moveRequested(0, 100)
    check("the cursor stops at the last file", card.changesView.cursor, 5)
    card.moveRequested(0, -100)
    check("and at the first", card.changesView.cursor, 0)
    sent = []; card.returnRequested(); card.activateRequested(0)
    check("Return shows the changes in the app and closes the card", [sent, dismissed], [[cmd(M.noticeArgs("changes", path))], 1])
    check("a later Space is not mistaken for Return", (function () { sent = []; card.activateRequested(0); return sent.length })(), 1)
    sent = []; card.textKey("s", 4 << 24)
    check("Ctrl+s is left alone", sent, [])

    sent = []; card.moveRequested(1, 0)
    check("l moves to the next tab", card.tab, "Pulls")
    card.moveRequested(-1, 0); card.tabRequested(1); card.tabRequested(-1)
    check("h, Tab and Shift+Tab move the tab", card.tab, "Changes")
    card.textKey("1", 0)
    check("1 is the Graph tab", card.tab, "Graph")
    card.textKey("2", 0)
    check("2 is the Changes tab", card.tab, "Changes")
    card.textKey("1", 0)
    dismissed = 0; sent = []; card.returnRequested(); card.activateRequested(0)
    check("Return on a commit opens the graph", [sent, dismissed], [[cmd(M.noticeArgs("graph", path))], 1])
    card.textKey("r", 0)
    check("r goes to the next repository", card.repo.name, "billing")
    card.textKey("r", 0)
    check("and round to the first", card.repo.name, "harbor")

    card.textKey("3", 0); sent = []; dismissed = 0
    card.returnRequested(); card.activateRequested(0)
    check("Return on a pull request opens its page", [sent, dismissed], [[cmd(M.noticeArgs("pull", "https://github.com/acme/harbor/pull/778"))], 1])

    card.textKey("4", 0); sent = []
    card.textKey("d", 0); card.moveRequested(0, 1); card.textKey("m", 0)
    check("d marks done and m mutes the thread under the cursor", sent, [cmd(M.threadArgs("1", false)), cmd(M.threadArgs("2", true))])
    card.textKey("2", 0); sent = []; card.textKey("d", 0)
    check("d does nothing outside the inbox", sent, [])

    card.textKey("c", 0)
    check("c opens the Changes tab", card.tab, "Changes")
  }

  function typing() {
    var path = "/work/harbor"
    check("c put the cursor in the commit box", card.changesView.typing, true)
    sent = []; card.changesView.commit()
    check("an empty message sends nothing", sent, [])
    check("and says why", card.changesView.reason, "Enter a commit message.")
    var message = 'Fix "retry"; $(rm -rf ~) `x`\nsecond line %s'
    card.changesView.draft = message
    check("a message with quotes, newline, % and a shell line is allowed", card.changesView.reason, "")
    card.changesView.commit()
    check("the commit goes as one argument", sent, [cmd(Model.commitArgs(path, message, false))])
    check("and the box is cleared", card.changesView.draft, "")
    sent = []; card.changesView.amending = true; card.changesView.draft = ""; card.changesView.commit()
    check("an amend needs no message", sent, [cmd(Model.commitArgs(path, "", true))])
    check("and the amend switch goes back off", card.changesView.amending, false)
    card.changesView.leave()
  }

  function others() {
    make({ feed: parsed, live: true, tab: "Changes" })
    card.pickedFromMenu("quit")
    check("Quit sends quit and keeps the card", [sent, dismissed], [[cmd(Model.plainArgs("quit"))], 0])
    sent = []; card.pickedFromMenu("settings")
    check("Settings opens the app's and closes the card", [sent, dismissed], [[cmd(Model.plainArgs("open-settings"))], 1])
    sent = []; card.pickedFromMenu("repository")
    check("Open Repository too", sent, [cmd(Model.plainArgs("open-repository"))])
    sent = []; card.pickedFromMenu("app")
    check("Open Git Atlas launches it", sent, [cmd(Model.startArgs())])
    dismissed = 0; card.menuOpen = true; card.closeRequested()
    check("Esc closes the menu first", [card.menuOpen, dismissed], [false, 0])
    card.closeRequested()
    check("and then the card", dismissed, 1)

    make({ feed: parsed, live: false, tab: "Changes" })
    card.textKey("s", 0); card.textKey("a", 0); card.returnRequested(); card.activateRequested(0); card.textKey("c", 0)
    check("with the app away no key sends anything", sent, [])
    check("and the card says so", card.away, true)

    make({ feed: null, live: false, tab: "Changes" })
    card.textKey("s", 0)
    check("with no feed at all it holds", sent, [])

    var empty = JSON.parse(JSON.stringify(feed)); empty.repos = []
    make({ feed: Model.parseFeed(JSON.stringify(empty)), live: true, tab: "Changes" })
    card.textKey("s", 0); card.textKey("a", 0); card.returnRequested(); card.activateRequested(0)
    check("with no repository open nothing is sent", sent, [])
    card.changesView.commit()
    check("nor a commit", sent, [])
  }

  Timer {
    interval: 500
    repeat: true
    running: true
    onTriggered: {
      if (root.step === 0) root.run()
      else if (root.step === 2) root.typing()
      else if (root.step === 3) root.others()
      else if (root.step === 4) { console.log("PREVIEW_DONE failed=" + root.failed); Qt.quit() }
      root.step++
    }
  }
}
