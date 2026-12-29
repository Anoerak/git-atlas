import QtQuick
import Quickshell
import qs.Commons as Commons
import "__PLUGIN__/Model.js" as Model

// The card in the language of the shell, and again after the language is changed while it shows: the words follow without a restart.
ShellRoot {
  id: root
  property int step: 0
  property var feed: __FEED__
  property var parsed: Model.parseFeed(JSON.stringify(feed))
  property var card: null
  property var words: null
  property var second: null
  property var wordsComponent: null
  property int failed: 0

  FloatingWindow {
    implicitWidth: 640
    implicitHeight: 540
    color: Commons.Color.background
    Item { id: host; anchors.fill: parent }
  }

  function check(name, got, want) {
    var ok = JSON.stringify(got) === JSON.stringify(want)
    if (!ok) failed++
    console.log("CHECK " + (ok ? "ok   " : "FAIL ") + name + (ok ? "" : "\n   got  " + JSON.stringify(got) + "\n   want " + JSON.stringify(want)))
  }
  function labels() { return card.tabs.map(function (tab) { return tab.label }) }

  Timer {
    interval: 700
    repeat: true
    running: true
    onTriggered: {
      if (root.step === 0) {
        // The bar widget makes its words when the shell loads the plugin; the card is made later, when it is opened.
        wordsComponent = Qt.createComponent("file://__PLUGIN__/Words.qml")
        if (wordsComponent.status !== Component.Ready) { console.log("PREVIEW_ERROR " + wordsComponent.errorString()); Qt.quit(); return }
        root.words = wordsComponent.createObject(host)
      } else if (root.step === 1) {
        var component = Qt.createComponent("file://__PLUGIN__/Card.qml")
        if (component.status !== Component.Ready) { console.log("PREVIEW_ERROR " + component.errorString()); Qt.quit(); return }
        root.card = component.createObject(host, { feed: root.parsed, live: true, tab: "Changes" })
        root.card.width = 600; root.card.height = 500
        // A second bar, on a screen that goes away before the language changes: the first one's words must carry on.
        root.second = wordsComponent.createObject(host)
      } else if (root.step === 2) {
        root.second.destroy()
      } else if (root.step === 3) {
        root.check("the shell speaks French", Commons.I18n.language, "fr")
        root.check("the tabs are in French", root.labels(), ["Graphe", "Modifications", "Pulls", "Bo\u00eete de r\u00e9ception"])
        root.check("the stopped operation is told in French", root.card.operation.title, "Un rebase est en cours")
        root.check("a text of the logic, with its place filled", Model.tooltip(root.parsed, { mode: "rest" }).indexOf("{") < 0, true)
        Quickshell.execDetached(["sh", "-c", "printf ja > \"$OMARCHY_LANGUAGE_FILE\""])
      } else if (root.step === 5) {
        root.check("the shell now speaks Japanese", Commons.I18n.language, "ja")
        root.check("the tabs follow, in the card that was already there", root.labels(), ["\u30b0\u30e9\u30d5", "\u5909\u66f4", "\u30d7\u30eb", "\u53d7\u4fe1\u30c8\u30ec\u30a4"])
        root.check("so does the stopped operation", root.card.operation.title, "rebase \u304c\u9032\u884c\u4e2d\u3067\u3059")
        root.check("and it is no longer the French", root.card.operation.title !== "Un rebase est en cours", true)
      } else if (root.step === 6) {
        console.log("PREVIEW_DONE failed=" + root.failed)
        Qt.quit()
      }
      root.step++
    }
  }
}
