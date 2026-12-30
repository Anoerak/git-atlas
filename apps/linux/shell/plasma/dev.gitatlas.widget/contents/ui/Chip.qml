import QtQuick
import org.kde.kirigami as Kirigami

// A small pill with an icon and a short text in a tint, as Chip.qml of the Omarchy widget draws it. A text that does not fit loses its start:
// the end of a branch name is the part that tells branches apart. The width it may have is set by the layout it is in. Given a
// `clicked` handler it takes the press, and shows it is there to press.
Rectangle {
  id: root

  property string text: ""
  property string icon: ""
  property color tint: Qt.darker(Kirigami.Theme.textColor, 1.45)
  property bool strong: false
  // Set for a chip that is pressed: only then it takes the press (and shows a hand), so that a chip in a row leaves the click to the row.
  property bool clickable: false
  // What the chip says in full, as a tooltip.
  property string tip: ""

  signal clicked()

  readonly property color fg: Kirigami.Theme.textColor
  readonly property real unit: Kirigami.Units.gridUnit / 18
  readonly property real pad: Math.round(16 * unit)
  readonly property real iconRoom: icon !== "" ? Math.round(14 * unit) + (text !== "" ? Math.round(5 * unit) : 0) : 0

  implicitHeight: Math.round(22 * unit)
  implicitWidth: natural.implicitWidth + pad + iconRoom
  radius: height / 2
  opacity: enabled ? 1 : 0.45
  color: strong ? Qt.rgba(tint.r, tint.g, tint.b, (root.clickable && press.hovered) ? 0.22 : 0.14) : Qt.rgba(fg.r, fg.g, fg.b, (root.clickable && press.hovered) ? 0.12 : 0.06)
  border.width: 1
  border.color: strong ? Qt.rgba(tint.r, tint.g, tint.b, 0.5) : Qt.rgba(fg.r, fg.g, fg.b, 0.16)

  // The text as it is, to measure.
  Text { id: natural; visible: false; textFormat: Text.PlainText; text: root.text }

  Row {
    anchors.centerIn: parent
    spacing: Math.round(5 * root.unit)
    Icon {
      visible: root.icon !== ""
      anchors.verticalCenter: parent.verticalCenter
      name: root.icon
      size: Math.round(14 * root.unit)
      color: root.strong ? root.tint : root.fg
    }
    Text {
      anchors.verticalCenter: parent.verticalCenter
      visible: root.text !== ""
      width: Math.max(0, Math.min(natural.implicitWidth, root.width - root.pad - root.iconRoom))
      elide: Text.ElideLeft
      textFormat: Text.PlainText
      text: root.text
      color: root.fg
    }
  }

  HoverHandler { id: press; enabled: root.clickable && root.enabled; cursorShape: Qt.PointingHandCursor }
  TapHandler { enabled: root.clickable && root.enabled; gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.clicked() }
  Tip { text: root.tip }
}
