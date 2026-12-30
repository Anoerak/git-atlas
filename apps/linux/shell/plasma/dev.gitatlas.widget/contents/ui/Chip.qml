import QtQuick
import org.kde.kirigami as Kirigami

// A small pill with a short text in a tint, as Chip.qml of the Omarchy widget draws it. A text that does not fit loses its start: the
// end of a branch name is the part that tells branches apart. The width it may have is set by the layout it is in.
Rectangle {
  id: root

  property string text: ""
  property color tint: Qt.darker(Kirigami.Theme.textColor, 1.45)
  property bool strong: false
  // What the chip says in full, as a tooltip.
  property string tip: ""

  readonly property color fg: Kirigami.Theme.textColor
  readonly property real unit: Kirigami.Units.gridUnit / 18
  readonly property real pad: Math.round(16 * unit)

  implicitHeight: Math.round(22 * unit)
  implicitWidth: natural.implicitWidth + pad
  radius: height / 2
  color: strong ? Qt.rgba(tint.r, tint.g, tint.b, 0.14) : Qt.rgba(fg.r, fg.g, fg.b, 0.06)
  border.width: 1
  border.color: strong ? Qt.rgba(tint.r, tint.g, tint.b, 0.5) : Qt.rgba(fg.r, fg.g, fg.b, 0.16)

  // The text as it is, to measure.
  Text { id: natural; visible: false; textFormat: Text.PlainText; text: root.text }

  Text {
    anchors.centerIn: parent
    width: Math.max(0, Math.min(natural.implicitWidth, root.width - root.pad))
    elide: Text.ElideLeft
    textFormat: Text.PlainText
    text: root.text
    color: root.fg
  }

  Tip { text: root.tip }
}
