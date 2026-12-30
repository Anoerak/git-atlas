import QtQuick
import Quickshell
import qs.Commons
import qs.Commons as Commons
import "__PLUGIN__/Model.js" as Model

// The tooltips of the card. There is no pointer offscreen, so this checks the text each part of a pull request row, an inbox row and a
// pill carries against what Model.js says it should, and then holds a few open (Tip.pinned) for the picture.
ShellRoot {
  id: root
  property int step: 0
  property var feed: __FEED__
  property var parsed: null
  property var pulls: null
  property var inbox: null

  // A plain window, not Quickshell's: its content item can be grabbed, and the tooltips live in the overlay that is part of it.
  Window {
    id: win
    width: 1120
    height: 560
    visible: true
    color: Commons.Color.background
    Rectangle { id: canvas; anchors.fill: parent; color: Commons.Color.background }
  }

  Component {
    id: frame
    Rectangle {
      width: Style.space(600) + 28; height: Style.space(380) + 28
      color: Commons.Color.popups.background
      border.width: 1
      border.color: Qt.rgba(1, 1, 1, 0.12)
      property alias slot: slot
      Item { id: slot; anchors.fill: parent; anchors.margins: 14 }
    }
  }

  function make(url, parent, props) {
    var component = Qt.createComponent(url)
    if (component.status !== Component.Ready) { console.log("PREVIEW_ERROR " + url + " " + component.errorString()); return null }
    var item = component.createObject(parent, props)
    if (!item) console.log("PREVIEW_ERROR could not create " + url + ": " + component.errorString())
    return item
  }

  function findAll(item, name, out) {
    if (item.objectName === name) out.push(item)
    for (var i = 0; i < item.children.length; i++) findAll(item.children[i], name, out)
    return out
  }

  // The tips of one kind, top to bottom as the rows are, leaving out the ones of rows that are only headings.
  function tips(card, name) {
    var all = findAll(card, name, []).filter(function (tip) { return tip.text !== "" })
    all.sort(function (a, b) { return a.mapToItem(card, 0, 0).y - b.mapToItem(card, 0, 0).y })
    return all
  }

  function expect(label, got, want) {
    var same = JSON.stringify(got) === JSON.stringify(want)
    console.log((same ? "CHECK ok " : "CHECK FAIL ") + label + (same ? "" : ": got " + JSON.stringify(got) + " want " + JSON.stringify(want)))
  }

  function setup() {
    var data = JSON.parse(JSON.stringify(root.feed))
    var when = new Date(Date.now() - 3 * 3600 * 1000).toISOString()
    data.pulls = []
    for (var i = 0; i < 7; i++) {
      data.pulls.push({ number: 100 + i, title: "Pull request number " + i + " with a title that is long enough to be cut by the card's width", repo: "Anoerak/git-atlas",
        url: "https://github.com/Anoerak/git-atlas/pull/" + (100 + i), author: "mira", section: i < 3 ? "review" : "mine",
        checks: ["success", "failure", "pending", "none"][i % 4], review: ["approved", "changesRequested", "required", "none"][(i + 1) % 4], updatedAt: when })
    }
    data.threads = []
    for (var j = 0; j < 6; j++) {
      data.threads.push({ id: "t" + j, repo: "Anoerak/git-atlas", title: "Thread number " + j + " about something that needs a look", reason: ["review_requested", "mention", "ci_activity"][j % 3],
        subjectType: ["PullRequest", "Issue", "CheckSuite"][j % 3], unread: j % 2 === 0, updatedAt: when, url: "https://github.com/Anoerak/git-atlas/pull/" + j })
    }
    data.activities = [
      { id: "a1", kind: "checks", repo: "git-atlas", title: "Checks failing", subtitle: "#100 Pull request number 0", icon: "checks", count: "3/5", tint: "alert", urgency: 70, body: { passed: 2, failed: 1, pending: 2 } },
      { id: "a2", kind: "operation", repo: "git-atlas", title: "Rebase stopped", subtitle: "retry-budget onto main", icon: "operation", count: "2", tint: "alert", urgency: 100, body: {} }
    ]
    root.parsed = Model.parseFeed(JSON.stringify(data))
    var a = frame.createObject(canvas, { x: 20, y: 20 })
    var b = frame.createObject(canvas, { x: 20 + Style.space(600) + 28 + 20, y: 20 })
    root.pulls = make("file://__PLUGIN__/Card.qml", a.slot, { width: Style.space(600), height: Style.space(380), feed: root.parsed, live: true, tab: "Pulls" })
    root.inbox = make("file://__PLUGIN__/Card.qml", b.slot, { width: Style.space(600), height: Style.space(380), feed: root.parsed, live: true, tab: "Inbox" })
  }

  function checks() {
    var now = Date.now()
    var order = root.parsed.pulls.filter(function (p) { return p.section === "review" }).concat(root.parsed.pulls.filter(function (p) { return p.section === "mine" }))
    var want = order.map(function (p) { return Model.pullTips(p, now) })
    var texts = function (name) { return tips(root.pulls, name).map(function (tip) { return tip.text }) }
    expect("the checks icon of each pull request row", texts("pulls-checks"), want.map(function (t) { return t.checks }))
    expect("the glyph of the checks of each pull request row", findAll(root.pulls, "pulls-checks-icon", []).filter(function (icon) { return icon.visible }).map(function (icon) { return icon.name }),
           order.map(function (p) { return Model.checksIcon(p.checks) }))
    expect("the four states of checks draw three different glyphs", ["success", "failure", "pending", "none"].map(Model.checksIcon).filter(function (name, at, all) { return all.indexOf(name) === at }).length, 3)
    expect("the number of each pull request row", texts("pulls-number"), want.map(function (t) { return t.number }))
    expect("the title of each pull request row", texts("pulls-title"), want.map(function (t) { return t.title }))
    expect("the repository and author of each pull request row", texts("pulls-meta"), want.map(function (t) { return t.meta }))

    var threads = root.parsed.threads.map(function (t) { return Model.threadTips(t, now) })
    var inbox = function (name) { return tips(root.inbox, name).map(function (tip) { return tip.text }) }
    expect("the dot of each inbox row", inbox("inbox-dot"), threads.map(function (t) { return t.dot }))
    expect("the title of each inbox row", inbox("inbox-title"), threads.map(function (t) { return t.title }))
    expect("the reason of each inbox row", inbox("inbox-meta"), threads.map(function (t) { return t.meta }))
    var chipTips = tips(root.inbox, "chip-tip").map(function (tip) { return tip.text })
    var count = function (text) { return chipTips.filter(function (t) { return t === text }).length }
    expect("a Done button with its key on each inbox row", count("Mark this thread as done (d)"), threads.length)
    expect("a Mute button with its key on each inbox row", count("Mute this thread (m)"), threads.length)

    var acts = root.parsed.activities.map(Model.activityTips)
    expect("the icon of each pill", tips(root.pulls, "chip-icon-tip").map(function (tip) { return tip.text }).filter(function (t) { return t !== "" })
      .slice(0, acts.length), acts.map(function (t) { return t.icon }))
    expect("the count of each pill", tips(root.pulls, "chip-count-tip").map(function (tip) { return tip.text }), acts.map(function (t) { return t.count }))
    expect("the text of each pill", tips(root.pulls, "chip-text-tip").map(function (tip) { return tip.text }), acts.map(function (t) { return t.text }))
    expect("the menu button", tips(root.pulls, "chip-tip").map(function (tip) { return tip.text }).indexOf("Options") >= 0, true)
    expect("the repository chip offers the next repository only when there is one", tips(root.pulls, "chip-tip").filter(function (tip) { return tip.text.indexOf("next repository") >= 0 }).length, root.parsed.repos.length > 1 ? 1 : 0)
  }

  // Some tooltips held open, in rows far enough apart that they do not cover each other.
  function pin() {
    var pick = function (card, name, indexes) { var all = tips(card, name); indexes.forEach(function (i) { if (all[i]) all[i].pinned = true }) }
    pick(root.pulls, "pulls-checks", [0])
    pick(root.pulls, "pulls-number", [2])
    pick(root.pulls, "pulls-title", [4])
    pick(root.pulls, "pulls-meta", [6])
    pick(root.pulls, "chip-count-tip", [0])
    pick(root.inbox, "inbox-dot", [0])
    pick(root.inbox, "inbox-title", [2])
    pick(root.inbox, "inbox-meta", [4])
  }

  Timer {
    interval: 700
    repeat: true
    running: true
    onTriggered: {
      if (root.step === 0) root.setup()
      else if (root.step === 2) root.checks()
      else if (root.step === 3) root.pin()
      else if (root.step === 5) {
        win.contentItem.grabToImage(function(result) {
          result.saveToFile("__SHOT__")
          console.log("PREVIEW_SAVED")
          Qt.quit()
        })
      }
      root.step++
    }
  }
}
