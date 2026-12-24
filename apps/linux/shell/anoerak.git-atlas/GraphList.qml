import QtQuick
import qs.Commons
import "Model.js" as Model

// The latest commits of the repository, newest first. Opening one shows the graph of that repository in the app.
Item {
  id: root

  property var repo: null
  property int cursor: 0
  property double now: Date.now()
  readonly property int count: repo ? repo.commits.length : 0
  signal run(var argv)
  signal show(var argv)
  onCountChanged: if (cursor >= count) cursor = Math.max(0, count - 1)

  function open() { if (repo) root.show(Model.noticeArgs("graph", repo.path)) }

  Tones { id: pal }
  readonly property var lanes: [pal.accent, "#7aa2f7", pal.ok, pal.running, "#c099ff", "#7dcfff"]

  Text {
    visible: root.count === 0
    anchors.centerIn: parent
    textFormat: Text.PlainText
    text: root.repo ? "No commits yet" : "No repository is open in Git Atlas"
    color: pal.dim
    font.family: Style.font.family
    font.pixelSize: Style.font.body
  }

  ListView {
    id: view
    anchors.fill: parent
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    model: root.repo ? root.repo.commits : []
    currentIndex: root.cursor
    onCurrentIndexChanged: positionViewAtIndex(currentIndex, ListView.Contain)

    delegate: ListRow {
      required property var modelData
      required property int index
      width: view.width
      selected: index === root.cursor
      onClicked: { root.cursor = index; root.open() }

      Rectangle {
        id: dot
        anchors.left: parent.left
        anchors.leftMargin: Style.space(10) + Math.min(modelData.column, 5) * Style.space(8)
        anchors.verticalCenter: parent.verticalCenter
        width: Style.space(8)
        height: width
        radius: width / 2
        color: root.lanes[modelData.color % root.lanes.length]
        border.width: modelData.merge ? 2 : 0
        border.color: pal.text
      }
      Row {
        id: refs
        anchors.left: parent.left
        anchors.leftMargin: Style.space(64)
        anchors.verticalCenter: parent.verticalCenter
        spacing: Style.space(4)
        Repeater {
          model: modelData.refs
          delegate: Chip { required property string modelData; text: modelData; tint: pal.accent }
        }
      }
      Text {
        anchors.left: refs.right
        anchors.leftMargin: modelData.refs.length ? Style.space(8) : 0
        anchors.right: authorText.left
        anchors.rightMargin: Style.space(8)
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        text: modelData.subject
        elide: Text.ElideRight
        color: pal.text
        font.family: Style.font.family
        font.pixelSize: Style.font.body
      }
      Text {
        id: authorText
        anchors.right: parent.right
        anchors.rightMargin: Style.space(10)
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        text: modelData.author + (modelData.time > 0 ? " · " + Model.ago((root.now - modelData.time * 1000) / 1000) : "")
        color: pal.dim
        font.family: Style.font.family
        font.pixelSize: Style.font.bodySmall
      }
    }
  }
}
