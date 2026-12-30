import QtQuick
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import "../code/Model.js" as Model
import "../code/shell_line.js" as Shell

// Git Atlas in a Plasma panel: its icon with the number of things that need you, and a popup with the repository, the pull requests and the
// inbox. It reads the feed the app writes (see README.md) and asks the app to act through `gapplication`; it keeps no token and talks
// to no server.
PlasmoidItem {
  id: root

  property var feed: null
  property double now: Date.now()
  property int sequence: 0
  // A feed to show without the app, for tests.
  property var preview: null
  readonly property var shown: preview ? Model.parseFeed(JSON.stringify(preview)) : feed
  readonly property bool live: preview ? preview.running !== false : Model.isLive(feed, now)
  readonly property var view: Model.barState(shown, live)
  readonly property bool hidden: view.mode === "hidden"
  // The words of the widget come from the catalogs it carries (contents/locale), by the English text itself. Without the Plasma
  // translation functions, as in the tests, the English stays.
  readonly property bool wordsSet: {
    Model.setTranslator(
      function (text) { return typeof i18n === "function" ? i18n(text) : text },
      function (one, many, n) { return typeof i18np === "function" ? i18np(one, many, n) : (n === 1 ? one : many) })
    return true
  }
  // A panel on the side has no room for the text of an activity.
  readonly property bool vertical: Plasmoid.formFactor === PlasmaCore.Types.Vertical

  Plasmoid.icon: "dev.gitatlas.GitAtlas"
  Plasmoid.status: hidden ? PlasmaCore.Types.HiddenStatus
    : (view.mode !== "away" && (view.count > 0 || view.alert) ? PlasmaCore.Types.NeedsAttentionStatus : PlasmaCore.Types.ActiveStatus)
  toolTipMainText: "Git Atlas"
  toolTipSubText: shown ? Model.tooltip(shown, view) : Model.tr("Git Atlas is not running")

  compactRepresentation: CompactRepresentation { host: root }
  fullRepresentation: FullRepresentation { host: root }

  // The command goes out as one line, every word quoted. A number after it keeps two equal commands apart for the engine.
  function act(argv) {
    if (!argv) return
    sequence += 1
    runner.connectSource(Shell.line(argv) + " # " + sequence)
  }

  P5Support.DataSource {
    id: runner
    engine: "executable"
    connectedSources: []
    interval: 0
    onNewData: function (source, data) {
      disconnectSource(source)
      if (source.indexOf("feed.json") !== -1) root.feed = Model.readFeedText(data["stdout"])
    }
  }

  Timer {
    interval: 3000
    repeat: true
    running: !root.preview
    triggeredOnStart: true
    onTriggered: {
      root.now = Date.now()
      // The same bounded read as the other two widgets: a regular file only, at most the limit of the model, ended after two seconds.
      runner.connectSource(Model.feedReadLine('"${XDG_STATE_HOME:-$HOME/.local/state}/git-atlas/feed.json"') + " # feed.json " + (++root.sequence))
    }
  }
}
