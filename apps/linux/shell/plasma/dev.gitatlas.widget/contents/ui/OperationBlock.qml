import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "../code/Model.js" as Model

// What git is stopped in, with what is needed to go on, as OperationBlock.qml of the Omarchy widget: the steps of a rebase as a bar, the commit
// it stopped at, the files in conflict, and Continue and Abort. The app does the work and asks before an abort; the card only asks.
Rectangle {
  id: root

  // From Model.operationView; null when nothing is stopped.
  property var view: null
  readonly property real unit: Kirigami.Units.gridUnit / 18
  readonly property color accentTint: view && view.stuck ? pal.alert : pal.running

  signal continueRequested()
  signal abortRequested()

  visible: !!view
  implicitHeight: visible ? column.implicitHeight + Math.round(20 * unit) : 0
  radius: Math.round(8 * unit)
  color: pal.wash
  border.width: 1
  border.color: pal.line

  Tones { id: pal }

  Column {
    id: column
    anchors.left: parent.left
    anchors.right: parent.right
    anchors.top: parent.top
    anchors.margins: Math.round(10 * root.unit)
    spacing: Math.round(6 * root.unit)

    Row {
      spacing: Math.round(6 * root.unit)
      Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: "operation"
        size: Math.round(14 * root.unit)
        color: root.accentTint
      }
      Text {
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        text: root.view ? root.view.title : ""
        color: root.accentTint
        font.bold: true
      }
    }

    // The steps: a segment each up to 40, one bar beyond that. Done is green, the step git stopped at is red while files are in conflict
    // and amber after, the rest is plain.
    Row {
      id: segments
      width: parent.width
      spacing: Math.round(3 * root.unit)
      visible: !!root.view && root.view.segments.length > 0
      Repeater {
        model: root.view ? root.view.segments : []
        delegate: Rectangle {
          required property string modelData
          width: (segments.width - segments.spacing * (root.view.segments.length - 1)) / root.view.segments.length
          height: Math.round(4 * root.unit)
          radius: height / 2
          color: modelData === "done" ? pal.ok : modelData === "now" ? pal.running : modelData === "stuck" ? pal.alert : pal.line
        }
      }
    }
    Rectangle {
      width: parent.width
      height: Math.round(4 * root.unit)
      radius: height / 2
      color: pal.line
      visible: !!root.view && root.view.total > 1 && root.view.segments.length === 0
      Rectangle {
        width: parent.width * (root.view ? root.view.fraction : 0)
        height: parent.height
        radius: height / 2
        color: pal.ok
      }
    }

    Row {
      visible: !!root.view && root.view.stoppedHash !== ""
      spacing: Math.round(6 * root.unit)
      width: parent.width
      Text { id: stoppedAt; textFormat: Text.PlainText; text: Model.tr("Stopped at"); color: pal.dim }
      Text { id: stoppedHash; textFormat: Text.PlainText; text: root.view ? root.view.stoppedHash : ""; color: pal.text; font.family: "monospace" }
      Text {
        width: Math.max(0, parent.width - stoppedAt.implicitWidth - stoppedHash.implicitWidth - parent.spacing * 2)
        textFormat: Text.PlainText
        text: root.view ? root.view.stoppedSubject : ""
        elide: Text.ElideRight
        color: pal.dim
      }
    }

    Text {
      width: parent.width
      textFormat: Text.PlainText
      text: root.view ? root.view.detail : ""
      wrapMode: Text.WordWrap
      color: pal.dim
    }

    Repeater {
      model: root.view ? root.view.files : []
      delegate: Item {
        required property var modelData
        width: column.width
        height: Math.round(20 * root.unit)
        Rectangle {
          id: badge
          anchors.verticalCenter: parent.verticalCenter
          width: Math.round(16 * root.unit)
          height: width
          radius: Math.round(4 * root.unit)
          color: Qt.rgba(pal.alert.r, pal.alert.g, pal.alert.b, 0.16)
          Text { anchors.centerIn: parent; textFormat: Text.PlainText; text: "U"; color: pal.alert; font.bold: true; font.pixelSize: Math.round(parent.height * 0.7) }
        }
        Text {
          id: fileName
          anchors.left: badge.right
          anchors.leftMargin: Math.round(8 * root.unit)
          anchors.verticalCenter: parent.verticalCenter
          textFormat: Text.PlainText
          text: modelData.name
          color: pal.text
          font.bold: true
        }
        Text {
          anchors.left: fileName.right
          anchors.leftMargin: Math.round(8 * root.unit)
          anchors.right: parent.right
          anchors.verticalCenter: parent.verticalCenter
          textFormat: Text.PlainText
          text: modelData.dir
          elide: Text.ElideMiddle
          color: pal.faint
        }
        Tip { text: modelData.path }
      }
    }
    Text {
      visible: !!root.view && root.view.more > 0
      textFormat: Text.PlainText
      text: root.view ? Model.tr("and {count} more", { count: root.view.more }) : ""
      color: pal.faint
    }

    Item {
      width: parent.width
      height: Math.round(26 * root.unit)
      Row {
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        spacing: Math.round(8 * root.unit)
        Chip {
          clickable: true
          strong: true
          tint: pal.ok
          text: Model.tr("Continue")
          enabled: !!root.view && root.view.canContinue
          tip: enabled ? Model.tr("Continue the {kind}", { kind: root.view ? root.view.kind : "" }) : Model.tr("Resolve the files in conflict first")
          onClicked: root.continueRequested()
        }
        Chip {
          clickable: true
          strong: true
          tint: pal.alert
          text: Model.tr("Abort {kind}", { kind: root.view ? root.view.kind : "" })
          tip: Model.tr("Abort the {kind}. Git Atlas asks first.", { kind: root.view ? root.view.kind : "" })
          onClicked: root.abortRequested()
        }
      }
    }
  }
}
