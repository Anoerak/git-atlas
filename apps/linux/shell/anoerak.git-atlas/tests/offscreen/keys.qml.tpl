import QtQuick
import QtTest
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
    // Only for its way of sending a real mouse press or key to the window: the test functions are ours.
    TestCase { id: events; name: "events"; when: false }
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

  function named(item, name) {
    if (item.objectName === name) return item
    for (var i = 0; i < item.children.length; i++) {
      var found = named(item.children[i], name)
      if (found) return found
    }
    return null
  }

  function blocks() {
    var path = "/work/harbor"
    make({ feed: parsed, live: true, tab: "Changes" })
    var block = card.operationBlock
    check("a stopped rebase shows its block with the steps", [block.visible, named(block, "operationTitle").text, block.view.segments], [true, "A rebase is in progress", ["done", "stuck", "todo", "todo", "todo"]])
    check("Continue is closed while a file is in conflict", named(block, "operationContinue").enabled, false)
    sent = []; dismissed = 0; named(block, "operationAbort").clicked()
    check("Abort asks the app, which asks the user, and closes the card", [sent, dismissed], [[cmd(Model.abortArgs(path))], 1])
    check("the pill of that operation is not repeated above the block", card.pills.filter(function (item) { return item.kind === "operation" }).length, 0)
    var lead = card.activityBlock
    check("the checks have a block under it with their bar", [lead.visible, named(lead, "activityTitle").text, named(lead, "activityBar").visible], [true, "Checks running", true])
    sent = []; dismissed = 0; lead.opened(lead.view.args)
    check("a press on it opens the pull request in the app", [sent, dismissed], [[cmd(Model.noticeArgs("pull", "https://github.com/acme/billing/pull/421"))], 1])

    var staged = JSON.parse(JSON.stringify(feed)); staged.repos[0].conflicts = []
    make({ feed: Model.parseFeed(JSON.stringify(staged)), live: true, tab: "Changes" })
    block = card.operationBlock
    check("with the files staged Continue opens", named(block, "operationContinue").enabled, true)
    sent = []; dismissed = 0; named(block, "operationContinue").clicked()
    check("Continue goes to the app and the card stays to show what happens", [sent, dismissed], [[cmd(Model.continueArgs(path))], 0])

    var quiet = JSON.parse(JSON.stringify(feed)); quiet.repos[0].operation = ""; quiet.activities = []
    make({ feed: Model.parseFeed(JSON.stringify(quiet)), live: true, tab: "Changes" })
    check("with nothing stopped and nothing going on neither block shows", [card.operationBlock.visible, card.activityBlock.visible], [false, false])
    make({ feed: parsed, live: false, tab: "Changes" })
    check("with the app away neither block shows", [card.operationBlock.visible, card.activityBlock.visible], [false, false])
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

  function labelsOf(entries) { return entries.map(function (e) { return e.separator ? "---" : e.label }) }
  function allNamed(item, name, out) {
    if (item.objectName === name && item.visible) out.push(item)
    for (var i = 0; i < item.children.length; i++) allNamed(item.children[i], name, out)
    return out
  }
  // The entries of the open menu, in the order of the menu.
  function choose(label) {
    var at = -1
    for (var i = 0; i < card.rowMenuEntries.length; i++) if (card.rowMenuEntries[i].label === label) at = i
    while (card.rowMenu.cursor < at) card.moveRequested(0, 1)
    while (card.rowMenu.cursor > at) card.moveRequested(0, -1)
    card.returnRequested(); card.activateRequested(0)
  }

  function menus() {
    var path = "/work/harbor"
    var M = Model
    var review = parsed.pulls.filter(function (p) { return p.section === "review" })

    make({ feed: parsed, live: true, tab: "Pulls" })
    card.textKey(".", 0)
    check("a dot opens the menu of the pull request under the cursor", [card.rowMenuOpen, card.rowMenuEntries], [true, M.pullMenu(review[0])])
    check("the menu starts on its first entry", card.rowMenu.cursor, 0)
    card.moveRequested(0, 1)
    check("down moves over the menu and not the list", [card.rowMenu.cursor, card.list.cursor], [1, 0])
    card.moveRequested(0, 1)
    check("and steps over a separator", card.rowMenu.cursor, 3)
    for (var n = 0; n < 5; n++) card.moveRequested(0, 1)
    check("and stops at the last entry", card.rowMenu.cursor, 4)
    for (n = 0; n < 5; n++) card.moveRequested(0, -1)
    check("and at the first", card.rowMenu.cursor, 0)
    card.tabRequested(1); card.textKey("2", 0); card.textKey("l", 0)
    check("the tabs stay while a menu is open", card.tab, "Pulls")
    dismissed = 0; card.closeRequested()
    check("Esc closes the menu and not the card", [card.rowMenuOpen, dismissed], [false, 0])
    sent = []; card.textKey(".", 0); card.textKey(".", 0)
    check("a dot while the menu is open closes it", card.rowMenuOpen, false)

    card.textKey(".", 0); sent = []; dismissed = 0; choose("Copy Link")
    check("Copy Link runs wl-copy with the address as one word and the card stays", [sent, dismissed, card.rowMenuOpen], [[cmd(["wl-copy", "--", review[0].url])], 0, false])
    card.textKey(".", 0); sent = []; dismissed = 0; choose("Open on GitHub")
    check("Open on GitHub shows the page and the card gets out of the way", [sent, dismissed], [[cmd(M.noticeArgs("web", review[0].url))], 1])
    card.textKey(".", 0); sent = []; dismissed = 0; choose("Show in Git Atlas")
    check("Show in Git Atlas asks for the pull request", [sent, dismissed], [[cmd(M.noticeArgs("pull", review[0].url))], 1])
    card.moveRequested(0, 1)
    card.textKey(".", 0)
    check("the menu is of the row the cursor is on", card.rowMenuEntries, M.pullMenu(review[1]))
    card.closeRequested()

    make({ feed: parsed, live: true, tab: "Inbox" })
    card.textKey(".", 0)
    check("the inbox menu is the thread's", labelsOf(card.rowMenuEntries), ["Open on GitHub", "---", "Done", "Mute", "---", "Copy Link"])
    sent = []; card.textKey("d", 0); card.textKey("m", 0)
    check("d and m do nothing while a menu is open", sent, [])
    choose("Mute")
    check("Mute asks the app and the card stays", [sent, dismissed], [[cmd(M.threadArgs("1", true))], 0])
    card.textKey(".", 0); sent = []; choose("Done")
    check("Done too", sent, [cmd(M.threadArgs("1", false))])

    make({ feed: parsed, live: true, tab: "Graph" })
    card.textKey(".", 0); sent = []
    var first = parsed.repos[0].commits[0]
    check("the graph menu is the commit's", card.rowMenuEntries, M.commitMenu(first, parsed.repos[0]))
    choose("Copy Commit Hash")
    check("Copy Commit Hash copies the whole hash", sent, [cmd(["wl-copy", "--", first.hash])])

    make({ feed: parsed, live: true, tab: "Changes" })
    card.textKey(".", 0)
    check("a file in conflict has no Stage", labelsOf(card.rowMenuEntries), ["Show in Git Atlas", "---", "Copy Path"])
    card.closeRequested(); card.moveRequested(0, 1); card.textKey(".", 0); sent = []
    check("a staged one offers Unstage first", card.rowMenuEntries[0].label, "Unstage")
    choose("Unstage")
    check("and Unstage sends it", sent, [cmd(M.stageArgs(path, "src/budget.rs", false))])

    make({ feed: parsed, live: false, tab: "Pulls" })
    card.textKey(".", 0)
    check("with the app away there is no menu", card.rowMenuOpen, false)
    make({ feed: Model.parseFeed(JSON.stringify(Object.assign({}, feed, { pulls: [] }))), live: true, tab: "Pulls" })
    card.textKey(".", 0)
    check("and none over an empty list", card.rowMenuOpen, false)
  }

  // The pointer: a real right press on a row, and a real click on an entry, sent to the window.
  function pointer() {
    var M = Model
    var review = parsed.pulls.filter(function (p) { return p.section === "review" })
    make({ feed: parsed, live: true, tab: "Pulls" })
    events.wait(200)
    var rows = allNamed(card, "pullRow", [])
    check("the pull request rows are drawn", rows.length >= 2, true)
    events.mouseClick(rows[1], rows[1].width / 2, rows[1].height / 2, Qt.RightButton)
    events.wait(200)
    check("a right press opens the menu of that row and moves the cursor to it", [card.rowMenuOpen, card.list.cursor, card.rowMenuEntries], [true, 1, M.pullMenu(review[1])])
    var menu = card.rowMenu
    var inside = menu.y >= 0 && menu.y + menu.height <= card.height && menu.x >= 0 && menu.x + menu.width <= card.width
    var clear = menu.y + menu.height <= card.rowMenuTop || menu.y >= card.rowMenuBottom
    check("the menu is inside the card and does not cover its row", inside && clear ? true : [menu.x, menu.y, menu.width, menu.height, card.rowMenuTop, card.rowMenuBottom, card.width, card.height], true)
    var entries = allNamed(card.rowMenu, "rowMenuEntry", [])
    check("it draws one row for each entry that is not a separator", entries.length, card.rowMenuEntries.filter(function (e) { return !e.separator }).length)
    sent = []; dismissed = 0
    events.mouseClick(entries[2], entries[2].width / 2, entries[2].height / 2, Qt.LeftButton)
    check("a click on Copy Link copies it and closes the menu", [sent, card.rowMenuOpen, dismissed], [[cmd(["wl-copy", "--", review[1].url])], false, 0])
    events.mouseClick(rows[0], rows[0].width / 2, rows[0].height / 2, Qt.RightButton)
    events.wait(200)
    check("a second right press opens the menu again", card.rowMenuOpen, true)
    events.mouseClick(card, card.width - 6, 6, Qt.LeftButton)
    check("a press anywhere else closes the menu and does nothing more", [card.rowMenuOpen, card.menuOpen, sent.length, dismissed], [false, false, 1, 0])

    make({ feed: parsed, live: true, tab: "Inbox" })
    events.wait(200)
    var threads = allNamed(card, "threadRow", [])
    events.mouseClick(threads[1], 60, threads[1].height / 2, Qt.RightButton)
    check("a right press on a thread opens its menu", [card.rowMenuOpen, card.list.cursor], [true, 1])
    card.closeRequested()
    make({ feed: parsed, live: true, tab: "Graph" })
    events.wait(200)
    var commits = allNamed(card, "commitRow", [])
    events.mouseClick(commits[2], 60, commits[2].height / 2, Qt.RightButton)
    check("and on a commit", [card.rowMenuOpen, card.list.cursor, labelsOf(card.rowMenuEntries)[0]], [true, 2, "Show in Graph"])
    card.closeRequested()
    make({ feed: parsed, live: true, tab: "Changes" })
    events.wait(200)
    var files = allNamed(card, "fileRow", [])
    events.mouseClick(files[1], 60, files[1].height / 2, Qt.RightButton)
    check("and on a file", [card.rowMenuOpen, card.list.cursor, labelsOf(card.rowMenuEntries)[0]], [true, 1, "Unstage"])
    card.closeRequested()

    make({ feed: parsed, live: true, tab: "Pulls" })
    card.forceActiveFocus()
    events.keyClick(Qt.Key_Menu)
    check("the Menu key opens the menu of the row under the cursor", [card.rowMenuOpen, card.rowMenuEntries], [true, M.pullMenu(review[0])])
    events.keyClick(Qt.Key_Menu)
    check("and closes it again", card.rowMenuOpen, false)
  }

  Timer {
    id: stepper
    interval: 500
    repeat: true
    running: true
    onTriggered: {
      // A step may wait for the scene, and this timer must not start the next one meanwhile.
      stepper.stop()
      var at = root.step++
      // A step that throws is a failure to report, not a reason to run it again and again.
      try {
        if (at === 0) root.run()
        else if (at === 2) root.typing()
        else if (at === 3) root.others()
        else if (at === 4) root.blocks()
        else if (at === 5) root.menus()
        else if (at === 6) root.pointer()
        else if (at === 7) { console.log("PREVIEW_DONE failed=" + root.failed); Qt.quit() }
      } catch (e) {
        root.failed++
        console.log("CHECK FAIL step " + at + " threw: " + e)
      }
      if (at < 7) stepper.start()
    }
  }
}
