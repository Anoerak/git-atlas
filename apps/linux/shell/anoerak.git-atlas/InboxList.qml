import QtQuick
import qs.Commons
import "Model.js" as Model

// The unread notifications. Opening one shows it on GitHub; Done and Mute are answered by the app, which tells GitHub.
Item {
  id: root

  property var feed: null
  property int cursor: 0
  readonly property int count: feed ? feed.threads.length : 0
  readonly property var current: feed && cursor >= 0 && cursor < feed.threads.length ? feed.threads[cursor] : null
  signal run(var argv)
  signal show(var argv)
  onCountChanged: if (cursor >= count) cursor = Math.max(0, count - 1)

  function open() { if (current && current.url) root.show(Model.noticeArgs("web", current.url)) }
  function done(mute) { if (current) root.run(Model.threadArgs(current.id, mute)) }

  Tones { id: pal }

  Text {
    visible: root.count === 0
    anchors.horizontalCenter: parent.horizontalCenter
    y: Style.space(40)
    textFormat: Text.PlainText
    text: !root.feed ? "" : (root.feed.signedIn ? "Nothing unread" : "Sign in to GitHub in Git Atlas")
    color: pal.dim
    font.family: Style.font.family
    font.pixelSize: Style.font.body
  }

  ListView {
    id: view
    anchors.fill: parent
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    model: root.feed ? root.feed.threads : []

    delegate: ListRow {
      required property var modelData
      required property int index
      width: view.width
      height: Style.space(34)
      selected: index === root.cursor
      onClicked: { root.cursor = index; root.open() }

      Rectangle {
        anchors.left: parent.left
        anchors.leftMargin: Style.space(10)
        anchors.verticalCenter: parent.verticalCenter
        width: Style.space(7)
        height: width
        radius: width / 2
        color: modelData.unread ? pal.accent : "transparent"
      }
      Column {
        anchors.left: parent.left
        anchors.leftMargin: Style.space(28)
        anchors.right: actions.left
        anchors.rightMargin: Style.space(8)
        anchors.verticalCenter: parent.verticalCenter
        Text {
          width: parent.width
          textFormat: Text.PlainText
          text: modelData.title
          elide: Text.ElideRight
          color: pal.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
        }
        Text {
          width: parent.width
          textFormat: Text.PlainText
          text: modelData.repo + " · " + modelData.reason.replace(/_/g, " ")
          elide: Text.ElideRight
          color: pal.dim
          font.family: Style.font.family
          font.pixelSize: Style.font.caption
        }
      }
      Row {
        id: actions
        anchors.right: parent.right
        anchors.rightMargin: Style.space(6)
        anchors.verticalCenter: parent.verticalCenter
        spacing: Style.space(4)
        Chip { icon: "check"; text: "Done"; onClicked: { root.cursor = index; root.done(false) } }
        Chip { icon: "mute"; text: "Mute"; onClicked: { root.cursor = index; root.done(true) } }
      }
    }
  }
}
