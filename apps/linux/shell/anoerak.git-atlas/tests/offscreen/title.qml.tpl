import QtQuick
import Quickshell
import qs.Commons
import qs.Commons as Commons
import "__PLUGIN__/Model.js" as Model

// The header of the card with a long repository and branch name, at three widths, and a chip of the same text a moment after the pointer
// came onto it: cut in the middle at rest, rolling after.
ShellRoot {
  id: root
  property int step: 0
  property var feed: __FEED__
  property var parsed: Model.parseFeed(JSON.stringify(feed))
  property var shown: []
  property var rolledChip: null
  property var longFeed: null
  property var swept: []

  Component {
    id: frame
    Rectangle {
      width: Style.space(600) + 28; height: Style.space(190) + 28
      color: Commons.Color.popups.background
      border.width: 1
      border.color: Qt.rgba(1, 1, 1, 0.12)
      property alias slot: slot
      Item { id: slot; anchors.fill: parent; anchors.margins: 14 }
    }
  }

  FloatingWindow {
    implicitWidth: 700
    implicitHeight: 900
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

  function cards() {
    var long = JSON.parse(JSON.stringify(root.feed))
    long.repos[0].name = "git-atlas"
    long.repos[0].branch = "anorak/feature/linux/graph-changes-and-settings"
    // A pull request title as long as real ones get.
    long.activities.forEach(function(a) { a.subtitle = "#6 [Linux] Document the feed, the Settings window and what was read about the shell, and more besides" })
    // The hint about switching shows only with two or more repositories, so there must be two.
    if (long.repos.length < 2) long.repos.push(JSON.parse(JSON.stringify(long.repos[0])))
    var parsed = Model.parseFeed(JSON.stringify(long))
    root.longFeed = parsed
    var widths = [Style.space(600), Style.space(400), Style.space(300)]
    for (var i = 0; i < widths.length; i++) {
      var f = frame.createObject(canvas, { x: 20, y: 20 + i * 200, width: widths[i] + 28, height: Style.space(190) + 28 })
      root.shown.push(make("file://__PLUGIN__/Card.qml", f.slot, { width: widths[i], height: Style.space(190), feed: parsed, live: true, tab: "Changes" }))
    }
    var chip = make("file://__PLUGIN__/Chip.qml", canvas, { x: 20, y: 640, icon: "app", rolls: true, limit: Style.space(260), text: "git-atlas · anorak/feature/linux/graph-changes-and-settings" })
    var whole = make("file://__PLUGIN__/Chip.qml", canvas, { x: 20, y: 680, icon: "app", rolls: true, text: "git-atlas · main" })
    var rolled = make("file://__PLUGIN__/Chip.qml", canvas, { x: 20, y: 720, icon: "app", rolls: true, limit: Style.space(260), text: "git-atlas · anorak/feature/linux/graph-changes-and-settings" })
    if (rolled) rolled.roll()
    root.rolledChip = rolled
    console.log((whole && whole.rollAt === 0 ? "CHECK ok" : "CHECK FAIL") + " a text that fits does not roll")
  }

  // Cards of many widths that sit far outside the window, only laid out: from a wide panel to a narrow one. (Not made invisible: a card
  // in a hidden parent would report its hint as hidden.)
  function sweep() {
    var ground = Qt.createQmlObject('import QtQuick; Item { x: -10000; y: 0 }', canvas)
    var widths = [1000, 900, 800, 700, 640, 600, 560, 520, 480, 440, 400, 360, 320, 280, 250]
    for (var i = 0; i < widths.length; i++) {
      var w = Style.space(widths[i])
      var f = frame.createObject(ground, { x: 0, y: 0, width: w + 28, height: Style.space(190) + 28 })
      root.swept.push(make("file://__PLUGIN__/Card.qml", f.slot, { width: w, height: Style.space(190), feed: root.longFeed, live: true, tab: "Changes" }))
    }
  }

  // Everything the card paints must stay inside it. What sits under an item that clips cannot be painted outside it, so the walk stops
  // there; an item that is not visible paints nothing.
  function outside(item, card, out) {
    if (!item.visible) return
    var left = item.mapToItem(card, 0, 0).x, right = item.mapToItem(card, item.width, 0).x
    if (item.width > 0 && (right > card.width + 0.5 || left < -0.5)) out.push(item)
    if (item.clip) return
    for (var i = 0; i < item.children.length; i++) outside(item.children[i], card, out)
  }

  function find(item, name) {
    if (item.objectName === name) return item
    for (var i = 0; i < item.children.length; i++) {
      var found = find(item.children[i], name)
      if (found) return found
    }
    return null
  }

  // The chip of the repository must end before the menu button starts, at every width, and a roll must have moved the text.
  function checks() {
    for (var i = 0; i < root.shown.length; i++) {
      var card = root.shown[i], chip = find(card, "repoChip"), menu = find(card, "menuChip")
      if (!chip || !menu) { console.log("CHECK FAIL card " + i + " has no chip or menu button"); continue }
      var end = chip.mapToItem(card, chip.width, 0).x, start = menu.mapToItem(card, 0, 0).x
      console.log((end <= start ? "CHECK ok" : "CHECK FAIL") + " card " + i + ": the chip ends at " + Math.round(end) + ", the menu button starts at " + Math.round(start))
    }
    // Whatever the width: the chip and the hint stay left of the menu button, the button stays inside the card, and the hint never
    // sits on the chip. At least one width must show the hint, or the check above would pass by never meeting it.
    var shownHint = 0, bad = 0
    for (var j = 0; j < root.swept.length; j++) {
      var c = root.swept[j], rc = find(c, "repoChip"), mc = find(c, "menuChip"), hint = find(c, "hint")
      if (!rc || !mc || !hint) { bad++; continue }
      var chipEnd = rc.mapToItem(c, rc.width, 0).x, menuStart = mc.mapToItem(c, 0, 0).x, menuEnd = mc.mapToItem(c, mc.width, 0).x
      var okChip = chipEnd <= menuStart && menuEnd <= c.width
      var okHint = true
      if (hint.visible) {
        shownHint++
        var hStart = hint.mapToItem(c, 0, 0).x, hEnd = hint.mapToItem(c, hint.width, 0).x
        okHint = hStart >= chipEnd && hEnd <= menuStart
      }
      if (!okChip || !okHint) {
        bad++
        console.log("CHECK FAIL width " + Math.round(c.width) + ": chip ends " + Math.round(chipEnd) + ", hint " + (hint.visible ? "shown" : "hidden") + ", menu " + Math.round(menuStart) + "-" + Math.round(menuEnd))
      }
    }
    console.log((bad === 0 ? "CHECK ok" : "CHECK FAIL") + " " + root.swept.length + " widths, nothing past the menu button or the card edge")
    var spill = 0
    for (var k = 0; k < root.swept.length; k++) {
      var found = []
      outside(root.swept[k], root.swept[k], found)
      if (found.length > 0) {
        spill++
        console.log("CHECK FAIL width " + Math.round(root.swept[k].width) + ": " + found.length + " parts reach past the card, first " + found[0] + (found[0].text ? " '" + found[0].text.substring(0, 30) + "'" : ""))
      }
    }
    console.log((spill === 0 ? "CHECK ok" : "CHECK FAIL") + " the whole card stays inside its own width at " + root.swept.length + " widths")
    console.log((shownHint > 0 && shownHint < root.swept.length ? "CHECK ok" : "CHECK FAIL") + " the hint showed at " + shownHint + " of " + root.swept.length + " widths and gave way at the others")
    console.log((root.rolledChip && root.rolledChip.rollAt < 0 ? "CHECK ok" : "CHECK FAIL") + " the chip rolled to " + (root.rolledChip ? Math.round(root.rolledChip.rollAt) : "none"))
  }

  Timer {
    interval: 700
    repeat: true
    running: true
    onTriggered: {
      if (root.step === 0) { root.cards(); root.sweep() }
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
