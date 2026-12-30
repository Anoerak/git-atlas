import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// The icon in the panel. At rest a small count when something needs you; while something is going on (a rebase that stopped, checks
// running, a push) the text of the most urgent activity beside it, in the colour of its kind, as the pill of the Omarchy bar. Dim while
// the app is not running.
Item {
  id: compact
  required property var host
  readonly property bool away: host.view.mode === "away"
  readonly property int count: host.view.count
  readonly property bool pill: host.view.mode === "pill" && !host.vertical
  readonly property string shownText: pill ? host.view.text : ""
  readonly property color tint: {
    var left = host.view.left
    if (!left) return Kirigami.Theme.textColor
    if (left.tint === "alert") return Kirigami.Theme.negativeTextColor
    if (left.tint === "success") return Kirigami.Theme.positiveTextColor
    if (left.tint === "running") return Kirigami.Theme.highlightColor
    return Kirigami.Theme.textColor
  }

  implicitWidth: pill
    ? icon.width + Kirigami.Units.smallSpacing + label.width
    : Kirigami.Units.iconSizes.smallMedium + (count > 0 ? badge.width / 2 : 0)
  implicitHeight: Kirigami.Units.iconSizes.smallMedium
  Layout.minimumWidth: implicitWidth
  Layout.preferredWidth: implicitWidth

  Kirigami.Icon {
    id: icon
    anchors.left: parent.left
    anchors.verticalCenter: parent.verticalCenter
    width: Kirigami.Units.iconSizes.smallMedium
    height: width
    source: "dev.gitatlas.GitAtlas-symbolic"
    fallback: "dev.gitatlas.GitAtlas"
    opacity: compact.away ? 0.45 : 1
  }

  QQC.Label {
    id: label
    visible: compact.pill
    anchors.left: icon.right
    anchors.leftMargin: Kirigami.Units.smallSpacing
    anchors.verticalCenter: parent.verticalCenter
    width: Math.min(implicitWidth, Kirigami.Units.gridUnit * 16)
    elide: Text.ElideRight
    textFormat: Text.PlainText
    text: compact.shownText
    color: compact.tint
  }

  Rectangle {
    id: badge
    visible: compact.count > 0 && !compact.away && !compact.pill
    anchors.right: parent.right
    anchors.top: parent.top
    width: Math.max(height, countLabel.implicitWidth + 4)
    height: Kirigami.Units.gridUnit * 0.9
    radius: height / 2
    color: Kirigami.Theme.neutralTextColor
    Text {
      id: countLabel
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
