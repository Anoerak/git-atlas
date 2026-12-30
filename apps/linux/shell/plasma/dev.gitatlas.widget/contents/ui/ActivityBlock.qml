import QtQuick
import org.kde.kirigami as Kirigami
import "../code/Model.js" as Model

// The details of the most urgent activity that is not a stopped operation, as ActivityBlock.qml of the Omarchy widget: what it is, the checks as a
// bar by outcome, and how long a push, fetch or pull has run. A press opens what it is about in Git Atlas.
Rectangle {
  id: root

  // From Model.leadView; null when there is nothing to show.
  property var view: null
  readonly property real unit: Kirigami.Units.gridUnit / 18
  readonly property color tint: view ? pal.tint(view.tint) : pal.accent
  // The clock of the elapsed time: runs only while a run is shown.
  property double clock: Date.now()

  signal opened(var argv)

  visible: !!view
  implicitHeight: visible ? column.implicitHeight + Math.round(20 * unit) : 0
  radius: Math.round(8 * unit)
  color: pal.wash
  border.width: 1
  border.color: pal.line

  Tones { id: pal }

  Timer {
    interval: 1000
    repeat: true
    running: root.visible && !!root.view && root.view.startedAt > 0
    onTriggered: root.clock = Date.now()
  }

  Column {
    id: column
    anchors.left: parent.left
    anchors.right: parent.right
    anchors.top: parent.top
    anchors.margins: Math.round(10 * root.unit)
    spacing: Math.round(6 * root.unit)

    Row {
      width: parent.width
      spacing: Math.round(6 * root.unit)
      Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: root.view ? root.view.icon : "app"
        size: Math.round(14 * root.unit)
        color: root.tint
      }
      Text {
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        text: root.view ? root.view.title : ""
        color: root.tint
        font.bold: true
      }
      Text {
        anchors.verticalCenter: parent.verticalCenter
        visible: text !== ""
        textFormat: Text.PlainText
        text: root.view ? Model.elapsedText(root.view.startedAt, root.clock) : ""
        color: pal.faint
      }
    }

    Repeater {
      model: root.view ? root.view.lines : []
      delegate: Text {
        required property string modelData
        required property int index
        width: column.width
        textFormat: Text.PlainText
        text: modelData
        elide: Text.ElideRight
        color: index === 0 ? pal.text : pal.dim
      }
    }

    // The checks by outcome: passed, failed and still running, as shares of the whole.
    Row {
      id: bar
      width: parent.width
      spacing: Math.round(2 * root.unit)
      visible: !!root.view && root.view.bar.length > 0
      readonly property real total: {
        var sum = 0
        for (var i = 0; root.view && i < root.view.bar.length; i++) sum += root.view.bar[i].n
        return sum
      }
      Repeater {
        model: root.view ? root.view.bar : []
        delegate: Rectangle {
          required property var modelData
          visible: modelData.n > 0 && bar.total > 0
          width: bar.total > 0 ? Math.max(Math.round(3 * root.unit), (bar.width - bar.spacing * 2) * modelData.n / bar.total) : 0
          height: Math.round(4 * root.unit)
          radius: height / 2
          color: pal.tint(modelData.tint)
        }
      }
    }
    Text {
      visible: !!root.view && root.view.words !== ""
      textFormat: Text.PlainText
      text: root.view ? root.view.words : ""
      color: pal.faint
    }
  }

  TapHandler {
    enabled: !!root.view && !!root.view.args
    onTapped: root.opened(root.view.args)
  }
}
