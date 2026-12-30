import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// The widget in the panel, drawn as the bar of Omarchy draws it (anoerak.git-atlas/BarWidget.qml), with the colours of the Plasma theme in
// place of those of the Omarchy theme. At rest the icon, and when something needs you an accent dot and its number. While something is going
// on (a rebase that stopped, checks running, a push) a capsule with the most urgent activity, its text scrolling when it is long, and beside
// it the next one. Dim while the app is not running. The icons are the ones of the Omarchy widget (Icon.qml, Icons.js).
Item {
  id: compact
  required property var host

  readonly property var view: host.view
  readonly property bool away: view.mode === "away"
  readonly property int count: view.count
  // A panel on the side has no room for the capsule.
  readonly property bool pill: view.mode === "pill" && !host.vertical
  readonly property string shownText: pill ? view.text : ""

  // The tones of Tones.qml, from the Plasma theme.
  readonly property color fg: Kirigami.Theme.textColor
  readonly property color dim: Qt.darker(fg, 1.45)
  readonly property color muted: Kirigami.Theme.disabledTextColor
  readonly property color accent: Kirigami.Theme.highlightColor
  readonly property color alertTone: Kirigami.Theme.negativeTextColor
  readonly property color runningTone: Kirigami.Theme.neutralTextColor
  readonly property color okTone: Kirigami.Theme.positiveTextColor
  readonly property color line: Qt.rgba(fg.r, fg.g, fg.b, 0.16)
  readonly property color wash: Qt.rgba(fg.r, fg.g, fg.b, 0.06)
  function tint(name) {
    return name === "alert" ? alertTone : name === "running" ? runningTone : name === "success" ? okTone : accent
  }

  // The sizes of the Omarchy widget (written for a 16 pixel unit), scaled with the Plasma unit.
  readonly property real unit: Kirigami.Units.gridUnit / 18
  function space(n) { return Math.round(n * unit) }
  readonly property int maxTitle: space(190)

  implicitWidth: (pill ? pillBox.width : restRow.implicitWidth) + space(16)
  implicitHeight: Kirigami.Units.iconSizes.smallMedium
  Layout.minimumWidth: implicitWidth
  Layout.preferredWidth: implicitWidth

  Row {
    id: restRow
    visible: !compact.pill
    anchors.centerIn: parent
    spacing: compact.space(6)

    Icon {
      anchors.verticalCenter: parent.verticalCenter
      name: "app"
      size: compact.space(18)
      color: compact.away ? compact.muted : (compact.count > 0 ? compact.fg : compact.dim)
    }
    Rectangle {
      visible: !compact.away && compact.count > 0
      anchors.verticalCenter: parent.verticalCenter
      width: compact.space(6)
      height: width
      radius: width / 2
      color: compact.accent
    }
    Text {
      objectName: "rest-attention-count"
      visible: !compact.away && compact.count > 0
      anchors.verticalCenter: parent.verticalCenter
      textFormat: Text.PlainText
      text: compact.count > 99 ? "99+" : String(compact.count)
      color: compact.accent
      font.bold: true
    }
  }

  Rectangle {
    id: pillBox
    visible: compact.pill
    anchors.centerIn: parent
    height: compact.space(22)
    width: pillRow.implicitWidth + compact.space(18)
    radius: height / 2
    color: compact.wash
    border.width: 1
    border.color: compact.view.alert ? Qt.rgba(compact.alertTone.r, compact.alertTone.g, compact.alertTone.b, 0.5) : compact.line

    Row {
      id: pillRow
      anchors.centerIn: parent
      spacing: compact.space(6)

      Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: compact.view.left ? compact.view.left.icon : "app"
        size: compact.space(14)
        color: compact.view.left ? compact.tint(compact.view.left.tint) : compact.fg
      }
      Text {
        visible: !!compact.view.left && compact.view.left.count !== ""
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        text: compact.view.left ? compact.view.left.count : ""
        color: compact.view.left ? compact.tint(compact.view.left.tint) : compact.fg
        font.bold: true
      }
      Item {
        id: clip
        anchors.verticalCenter: parent.verticalCenter
        width: Math.min(compact.maxTitle, title.implicitWidth)
        height: title.implicitHeight
        clip: true

        Text {
          id: title
          textFormat: Text.PlainText
          text: compact.view.text
          color: compact.fg
          property bool needsScroll: implicitWidth > clip.width
          // Stopped, the line is cut with an ellipsis rather than mid-letter.
          width: scroll.running || !needsScroll ? implicitWidth : clip.width
          elide: scroll.running ? Text.ElideNone : Text.ElideRight

          // The scroll redraws the panel at every frame, so it runs only while the capsule is shown and the text does not fit.
          NumberAnimation on x {
            id: scroll
            running: title.needsScroll && compact.visible && compact.pill
            onRunningChanged: if (!running) title.x = 0
            loops: Animation.Infinite
            duration: Math.max(6000, title.implicitWidth * 25)
            from: clip.width
            to: -title.implicitWidth
          }
        }
      }
      Icon {
        visible: !!compact.view.right
        anchors.verticalCenter: parent.verticalCenter
        name: compact.view.right ? compact.view.right.icon : "app"
        size: compact.space(14)
        color: compact.view.right ? compact.tint(compact.view.right.tint) : compact.fg
      }
      Text {
        visible: !!compact.view.right && compact.view.right.count !== ""
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        text: compact.view.right ? compact.view.right.count : ""
        color: compact.view.right ? compact.tint(compact.view.right.tint) : compact.fg
        font.bold: true
      }
    }
  }

  MouseArea {
    anchors.fill: parent
    acceptedButtons: Qt.LeftButton | Qt.MiddleButton
    cursorShape: Qt.PointingHandCursor
    onClicked: function (mouse) {
      if (mouse.button === Qt.MiddleButton) compact.host.act(["gapplication", "launch", "dev.gitatlas.GitAtlas"])
      else compact.host.expanded = !compact.host.expanded
    }
  }
}
