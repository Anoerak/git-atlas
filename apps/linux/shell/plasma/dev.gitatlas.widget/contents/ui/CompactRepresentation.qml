import QtQuick
import org.kde.kirigami as Kirigami

// The icon in the panel, with a small count when something needs you; dim while the app is not running.
Item {
  id: compact
  required property var host
  readonly property bool away: host.view.mode === "away"
  readonly property int count: host.view.count

  implicitWidth: Kirigami.Units.iconSizes.smallMedium + (count > 0 ? badge.width / 2 : 0)
  implicitHeight: Kirigami.Units.iconSizes.smallMedium

  Kirigami.Icon {
    id: icon
    anchors.verticalCenter: parent.verticalCenter
    width: Kirigami.Units.iconSizes.smallMedium
    height: width
    source: "dev.gitatlas.GitAtlas-symbolic"
    fallback: "dev.gitatlas.GitAtlas"
    opacity: compact.away ? 0.45 : 1
  }

  Rectangle {
    id: badge
    visible: compact.count > 0 && !compact.away
    anchors.right: parent.right
    anchors.top: parent.top
    width: Math.max(height, label.implicitWidth + 4)
    height: Kirigami.Units.gridUnit * 0.9
    radius: height / 2
    color: Kirigami.Theme.neutralTextColor
    Text {
      id: label
      anchors.centerIn: parent
      text: compact.count > 99 ? "99+" : String(compact.count)
      textFormat: Text.PlainText
      color: Kirigami.Theme.backgroundColor
      font.pixelSize: Math.round(parent.height * 0.72)
      font.bold: true
    }
  }

  MouseArea {
    anchors.fill: parent
    acceptedButtons: Qt.LeftButton | Qt.MiddleButton
    onClicked: function (mouse) {
      if (mouse.button === Qt.MiddleButton) compact.host.act(["gapplication", "launch", "dev.gitatlas.GitAtlas"])
      else compact.host.expanded = !compact.host.expanded
    }
  }
}
