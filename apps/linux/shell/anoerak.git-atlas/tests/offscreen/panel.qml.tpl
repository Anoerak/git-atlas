import QtQuick
import Quickshell
import qs.Commons as Commons
import "__PLUGIN__/Model.js" as Model

ShellRoot {
  id: root
  property int step: 0
  property var feed: __FEED__
  property var widget: null

  FloatingWindow {
    implicitWidth: 700
    implicitHeight: 200
    color: Commons.Color.background
    Item { id: host; anchors.fill: parent }
  }

  Timer {
    interval: 500
    repeat: true
    running: true
    onTriggered: {
      if (root.step === 0) {
        var component = Qt.createComponent("file://__PLUGIN__/BarWidget.qml")
        if (component.status !== Component.Ready) { console.log("PREVIEW_ERROR " + component.errorString()); Qt.quit(); return }
        root.widget = component.createObject(host, { moduleName: "preview", height: 34, preview: root.feed })
        console.log("WIDGET_MADE " + !!root.widget)
      } else if (root.step === 2) {
        console.log("OPENING popupOpen=" + root.widget.popupOpen)
        root.widget.toggle()
      } else if (root.step === 5) {
        console.log("AFTER_DISMISS popupOpen=" + root.widget.popupOpen)
      } else if (root.step === 6) { console.log("PREVIEW_DONE"); Qt.quit() }
      root.step++
    }
  }
}
