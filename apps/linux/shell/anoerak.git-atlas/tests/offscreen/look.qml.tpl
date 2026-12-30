import QtQuick
import Quickshell
import qs.Commons
import qs.Commons as Commons
import "__PLUGIN__/Model.js" as Model

ShellRoot {
  id: root
  property int step: 0
  property var feed: __FEED__
  property var parsed: Model.parseFeed(JSON.stringify(feed))
  property var quiet: JSON.parse(JSON.stringify(feed))
  property var one: JSON.parse(JSON.stringify(feed))

  Component {
    id: strip
    Rectangle { width: 640; height: Style.bar.sizeHorizontal + 8; color: Commons.Color.bar.background }
  }
  Component {
    id: frame
    Rectangle {
      width: Style.space(600) + 28; height: Style.space(500) + 28
      color: Commons.Color.popups.background
      border.width: 1
      border.color: Qt.rgba(1, 1, 1, 0.12)
      property alias slot: slot
      Item { id: slot; anchors.fill: parent; anchors.margins: 14 }
    }
  }

  FloatingWindow {
    implicitWidth: 1260
    implicitHeight: 2200
    color: Commons.Color.background
    Rectangle { id: canvas; anchors.fill: parent; color: Commons.Color.background }
  }

  function make(url, parent, props) {
    var component = Qt.createComponent(url)
    if (component.status !== Component.Ready) { console.log("PREVIEW_ERROR " + url + " " + component.errorString()); return null }
    var item = component.createObject(parent, props)
    if (!item) console.log("PREVIEW_ERROR could not create " + url + ": " + component.errorString())
    return item
  }

  function bars() {
    root.quiet.activities = []
    root.one.activities = [root.one.activities[1]]
    var states = [
      { preview: null },
      { preview: root.quiet },
      { preview: root.feed },
      { preview: root.one },
    ]
    for (var i = 0; i < states.length; i++) {
      var row = strip.createObject(canvas, { x: 20, y: 20 + i * 48 })
      var w = make("file://__PLUGIN__/BarWidget.qml", row, { moduleName: "preview", height: Style.bar.sizeHorizontal, preview: states[i].preview, withPanel: false })
      if (w) { w.anchors.verticalCenter = row.verticalCenter; w.anchors.right = row.right; w.anchors.rightMargin = 40; root.widgets.push(w) }
    }
  }

  property var widgets: []

  function findAll(item, name, out) {
    if (item.objectName === name) out.push(item)
    for (var i = 0; i < item.children.length; i++) findAll(item.children[i], name, out)
    return out
  }

  function expect(label, got, want) {
    var a = JSON.stringify(got), b = JSON.stringify(want)
    console.log(a === b ? "CHECK ok " + label : "CHECK FAIL " + label + ": got " + a + " want " + b)
  }

  // At rest the bar draws the number of things that need the user; away it draws none. (While an activity runs the pill takes its
  // place, as in the macOS notch.)
  function checks() {
    var counts = function (w) {
      var out = []
      findAll(w, "rest-attention-count", []).forEach(function (text) { if (text.visible) out.push(text.text) })
      return out
    }
    var total = String(root.parsed.needs.total)
    expect("the bar widget draws no count while the app is away", counts(root.widgets[0]), [])
    expect("the bar widget draws the count at rest", counts(root.widgets[1]), [total])
  }

  function cards() {
    var shown = [
      { tab: "Changes" }, { tab: "Graph" },
      { tab: "Pulls" }, { tab: "Inbox" },
      { tab: "Changes", away: true }, { tab: "Changes", menuOpen: true },
      // The menu of a row: on a pull request, and on a file (opened a moment later, when the rows are there).
      { tab: "Pulls", rowMenu: 1 }, { tab: "Changes", rowMenu: 1 },
    ]
    root.withMenu = []
    for (var i = 0; i < shown.length; i++) {
      var f = frame.createObject(canvas, { x: 20 + (i % 2) * 540, y: 240 + Math.floor(i / 2) * 460 })
      var props = { width: Style.space(600), height: Style.space(500), feed: shown[i].away ? null : root.parsed, live: !shown[i].away, tab: shown[i].tab, menuOpen: !!shown[i].menuOpen }
      var card = make("file://__PLUGIN__/Card.qml", f.slot, props)
      if (shown[i].rowMenu !== undefined) root.withMenu.push({ card: card, row: shown[i].rowMenu })
    }
  }
  property var withMenu: []
  function menus() {
    for (var i = 0; i < withMenu.length; i++) {
      withMenu[i].card.list.cursor = withMenu[i].row
      withMenu[i].card.openMenuOfCursor()
    }
  }

  Timer {
    interval: 700
    repeat: true
    running: true
    onTriggered: {
      if (root.step === 0) { root.bars(); root.cards() }
      else if (root.step === 2) root.menus()
      else if (root.step === 3) root.checks()
      else if (root.step === 4) {
        canvas.grabToImage(function(result) {
          result.saveToFile("__SHOT__")
          console.log("PREVIEW_SAVED")
          Qt.quit()
        })
      }
      root.step++
    }
  }
}
