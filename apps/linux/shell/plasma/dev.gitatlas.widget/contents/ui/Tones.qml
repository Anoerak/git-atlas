import QtQuick
import org.kde.kirigami as Kirigami
import "../code/contrast.js" as Contrast

// The colours of the widget, from the Plasma theme, with the names of Tones.qml of the Omarchy widget. contrast.js moves each one
// only as far as it takes to read on `ground`, which the widget paints opaque. An item and not an object so that the theme
// attaches to it, and follows the theme of whatever it sits in.
Item {
  id: root
  visible: false
  width: 0
  height: 0

  readonly property var made: Contrast.tones({
    ground: Kirigami.Theme.backgroundColor, text: Kirigami.Theme.textColor, accent: Kirigami.Theme.highlightColor,
    alert: Kirigami.Theme.negativeTextColor, running: Kirigami.Theme.neutralTextColor, ok: Kirigami.Theme.positiveTextColor
  })

  function solid(colour) { return Qt.rgba(colour.r, colour.g, colour.b, 1) }

  readonly property color ground: solid(made.ground)
  readonly property color text: solid(made.text)
  readonly property color dim: solid(made.dim)
  readonly property color faint: solid(made.faint)
  // A border that says where a control ends; `line` only separates.
  readonly property color edge: solid(made.edge)
  readonly property color accent: solid(made.accent)
  readonly property color alert: solid(made.alert)
  readonly property color running: solid(made.running)
  readonly property color ok: solid(made.ok)
  readonly property var lanes: made.lanes.map(function (colour) { return root.solid(colour) })
  readonly property color line: Qt.rgba(text.r, text.g, text.b, 0.16)
  readonly property color wash: Qt.rgba(text.r, text.g, text.b, Contrast.WASH)
  readonly property color lift: Qt.rgba(text.r, text.g, text.b, Contrast.LIFT)

  function tint(name) {
    return name === "alert" ? alert : name === "running" ? running : name === "success" ? ok : accent
  }
}
