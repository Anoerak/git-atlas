import QtQuick
import qs.Commons

// A small pill: an optional icon and a short text, in a tint.
Rectangle {
  id: root

  property string icon: ""
  property string text: ""
  property string count: ""
  property color tint: pal.dim
  property bool strong: false
  // A width the whole chip must stay within; a longer text loses its start, the end of a branch name being the part that tells them apart. Only for chips of a text alone.
  property real limit: 0
  signal clicked()

  implicitHeight: Style.space(22)
  implicitWidth: (limit > 0 ? Math.min(row.implicitWidth, limit - Style.space(16)) : row.implicitWidth) + Style.space(16)
  radius: height / 2
  color: strong ? Qt.rgba(tint.r, tint.g, tint.b, 0.14) : pal.wash
  border.width: 1
  border.color: strong ? Qt.rgba(tint.r, tint.g, tint.b, 0.5) : pal.line

  Tones { id: pal }

  Row {
    id: row
    anchors.centerIn: parent
    spacing: Style.space(6)
    Icon {
      visible: root.icon !== ""
      anchors.verticalCenter: parent.verticalCenter
      name: root.icon
      size: Style.space(13)
      color: root.tint
    }
    Text {
      visible: root.count !== ""
      anchors.verticalCenter: parent.verticalCenter
      textFormat: Text.PlainText
      text: root.count
      color: root.tint
      font.family: Style.font.family
      font.pixelSize: Style.font.bodySmall
      font.bold: true
    }
    Text {
      visible: root.text !== ""
      anchors.verticalCenter: parent.verticalCenter
      width: root.limit > 0 ? Math.min(implicitWidth, Math.max(0, root.limit - Style.space(16))) : implicitWidth
      elide: Text.ElideLeft
      textFormat: Text.PlainText
      text: root.text
      color: pal.text
      font.family: Style.font.family
      font.pixelSize: Style.font.bodySmall
    }
  }

  TapHandler { onTapped: root.clicked() }
  HoverHandler { cursorShape: Qt.PointingHandCursor }
}
