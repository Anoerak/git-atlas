import QtQuick
import org.kde.kirigami as Kirigami

// The colours of the widget, all from the Plasma theme, with the names of Tones.qml of the Omarchy widget. An item and not an object so that
// the theme attaches to it, and follows the theme of whatever it sits in.
Item {
  id: root
  visible: false
  width: 0
  height: 0

  readonly property color text: Kirigami.Theme.textColor
  readonly property color dim: Qt.darker(text, 1.45)
  readonly property color faint: Qt.darker(text, 2.1)
  readonly property color accent: Kirigami.Theme.highlightColor
  readonly property color alert: Kirigami.Theme.negativeTextColor
  readonly property color running: Kirigami.Theme.neutralTextColor
  readonly property color ok: Kirigami.Theme.positiveTextColor
  readonly property color ground: Kirigami.Theme.backgroundColor
  readonly property color line: Qt.rgba(text.r, text.g, text.b, 0.16)
  readonly property color wash: Qt.rgba(text.r, text.g, text.b, 0.06)
  readonly property color lift: Qt.rgba(text.r, text.g, text.b, 0.10)

  function tint(name) {
    return name === "alert" ? alert : name === "running" ? running : name === "success" ? ok : accent
  }
}
