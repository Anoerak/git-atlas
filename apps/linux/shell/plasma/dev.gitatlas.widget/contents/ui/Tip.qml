import QtQuick
import QtQuick.Controls as QQC

// A tooltip for the item it sits in, as Tip.qml of the Omarchy widget: declare it inside that item, and after the pointer has rested on the
// item for a moment the text shows just under it; it goes when the pointer leaves. An empty text shows nothing. It takes no clicks, so
// the item keeps them.
Item {
  id: root

  property string text: ""
  // Held open whatever the pointer does: for the offscreen runs, which have no pointer.
  property bool pinned: false

  anchors.fill: parent

  HoverHandler { id: hover }
  QQC.ToolTip {
    visible: root.text !== "" && (root.pinned || hover.hovered)
    delay: root.pinned ? 0 : 450
    text: root.text
    y: root.height + 4
    x: Math.max(0, (root.width - implicitWidth) / 2)
  }
}
