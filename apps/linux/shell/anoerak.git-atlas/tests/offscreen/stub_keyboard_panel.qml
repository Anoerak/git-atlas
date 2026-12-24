import QtQuick

// Stands in for the kit's KeyboardPanel in an offscreen check: the same properties and functions GitAtlasPanel uses, no layer shell.
Item {
  id: root
  property Item anchorItem: null
  property var owner: null
  property var bar: null
  property bool open: false
  property bool centerOnBar: false
  property Item focusTarget: null
  property real contentWidth: 0
  property real contentHeight: 0
  property Component content: null
  readonly property Item loadedContent: loader.item
  readonly property real loadedContentHeight: loader.item ? loader.item.implicitHeight : 0

  function fittedContentWidth(width, cap) { return width }
  function fittedContentHeight(height, cap) { return height + 24 }
  function close() { if (owner && "close" in owner) owner.close(); else open = false }

  onOpenChanged: console.log("PANEL_OPEN " + open)
  Loader { id: loader; active: !!root.content && root.open; sourceComponent: root.content; width: root.contentWidth; height: root.contentHeight }
  Connections {
    target: loader
    function onItemChanged() {
      if (!loader.item) return
      var card = loader.item
      console.log("PANEL_CARD size=" + root.contentWidth + "x" + root.contentHeight + " tab=" + card.tab + " live=" + card.live + " repo=" + (card.repo ? card.repo.name : "none") + " focusTarget=" + (root.focusTarget === card))
    }
  }
  Timer { interval: 600; running: !!loader.item; onTriggered: loader.item.dismissed() }
}
