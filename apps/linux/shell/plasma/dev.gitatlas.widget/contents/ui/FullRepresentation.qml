import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "../code/Model.js" as Model

// The popup: the repository and what it says, the live activities, and four tabs as in the card of the Omarchy widget. Every change is
// a command to the app; the files, threads and pull requests are the ones the app wrote to the feed.
Item {
  id: card
  required property var host
  readonly property var feed: host.shown
  readonly property bool away: !host.live || !feed
  readonly property var repo: Model.pickRepo(feed, repoPath)
  property string repoPath: ""
  property string tab: "Changes"
  property bool amend: false
  readonly property color accent: Kirigami.Theme.highlightColor
  readonly property var lanes: [accent, "#7aa2f7", Kirigami.Theme.positiveTextColor, Kirigami.Theme.neutralTextColor, "#c099ff", "#7dcfff"]

  Layout.minimumWidth: Kirigami.Units.gridUnit * 26
  Layout.minimumHeight: Kirigami.Units.gridUnit * 28
  implicitWidth: Layout.minimumWidth
  implicitHeight: Layout.minimumHeight

  function run(argv) { host.act(argv) }
  function show(argv) { host.act(argv); host.expanded = false }
  // The menu of a row. An entry that brings the app to the front closes the popup, one that copies or marks leaves it open.
  property alias rowMenu: rows
  function menu(entries) { rows.show(entries) }
  RowMenu {
    id: rows
    onPicked: function (entry) { if (entry.show) card.show(entry.argv); else card.run(entry.argv) }
  }
  function flat() {
    var rows = []
    var groups = Model.groupedFiles(repo)
    for (var i = 0; i < groups.length; i++) {
      rows.push({ header: true, key: groups[i].key, label: groups[i].label, count: groups[i].rows.length })
      for (var j = 0; j < groups[i].rows.length; j++) rows.push({ header: false, file: groups[i].rows[j] })
    }
    return rows
  }

  ColumnLayout {
    anchors.fill: parent
    anchors.margins: Kirigami.Units.smallSpacing
    spacing: Kirigami.Units.smallSpacing

    RowLayout {
      Layout.fillWidth: true
      QQC.Label {
        Layout.fillWidth: true
        elide: Text.ElideRight
        font.bold: true
        textFormat: Text.PlainText
        text: card.away ? "Git Atlas" : (card.repo ? card.repo.name + (card.repo.branch ? " \u00b7 " + card.repo.branch : "") : "Git Atlas")
      }
      QQC.ToolButton {
        visible: !card.away && !!card.feed && card.feed.repos.length > 1
        text: Model.tr("Next repository")
        icon.name: "go-next"
        display: QQC.AbstractButton.IconOnly
        onClicked: {
          var repos = card.feed.repos
          var at = 0
          for (var i = 0; i < repos.length; i++) if (card.repo && repos[i].path === card.repo.path) at = i
          card.repoPath = repos[(at + 1) % repos.length].path
        }
      }
      QQC.ToolButton {
        icon.name: "configure"
        text: Model.tr("Settings")
        display: QQC.AbstractButton.IconOnly
        onClicked: card.show(Model.plainArgs("open-settings"))
      }
    }

    QQC.Label {
      Layout.fillWidth: true
      elide: Text.ElideRight
      color: Kirigami.Theme.disabledTextColor
      textFormat: Text.PlainText
      text: card.away ? Model.tr("Git Atlas is not running") : Model.statusLine(card.tab, card.feed, card.repo, host.now)
    }

    Repeater {
      model: card.away ? [] : card.feed.activities
      delegate: QQC.Button {
        required property var modelData
        Layout.fillWidth: true
        flat: true
        text: (modelData.count ? modelData.count + "  " : "") + modelData.title + (modelData.subtitle ? " \u00b7 " + modelData.subtitle : "")
        icon.name: modelData.kind === "operation" ? "dialog-warning" : (modelData.kind === "push" ? "go-up" : "view-refresh")
        onClicked: card.show(Model.activityArgs(modelData))
      }
    }

    QQC.TabBar {
      id: tabs
      Layout.fillWidth: true
      visible: !card.away
      Repeater {
        model: Model.TABS
        delegate: QQC.TabButton {
          required property string modelData
          readonly property int badge: Model.badge(card.feed, modelData, card.repo)
          text: Model.tabLabel(modelData) + (badge > 0 ? "  (" + badge + ")" : "")
          checked: card.tab === modelData
          onClicked: card.tab = modelData
        }
      }
    }

    // The app is not there: the only thing to do is to start it.
    ColumnLayout {
      visible: card.away
      Layout.fillWidth: true
      Layout.fillHeight: true
      Item { Layout.fillHeight: true }
      QQC.Button {
        Layout.alignment: Qt.AlignHCenter
        text: Model.tr("Start Git Atlas")
        onClicked: card.run(Model.startArgs())
      }
      Item { Layout.fillHeight: true }
    }

    StackLayout {
      visible: !card.away
      Layout.fillWidth: true
      Layout.fillHeight: true
      currentIndex: Model.TABS.indexOf(card.tab)

      // Graph
      ListView {
        clip: true
        model: card.repo ? card.repo.commits : []
        delegate: QQC.ItemDelegate {
          id: commit
          required property var modelData
          width: ListView.view.width
          function showMenu() { card.menu(Model.commitMenu(commit.modelData, card.repo)) }
          TapHandler { acceptedButtons: Qt.RightButton; onTapped: commit.showMenu() }
          Keys.onMenuPressed: showMenu()
          contentItem: RowLayout {
            Rectangle {
              Layout.preferredWidth: Kirigami.Units.smallSpacing * 2
              Layout.preferredHeight: Layout.preferredWidth
              radius: width / 2
              color: card.lanes[commit.modelData.color % card.lanes.length]
            }
            QQC.Label {
              visible: commit.modelData.refs.length > 0
              textFormat: Text.PlainText
              text: commit.modelData.refs[0] + (commit.modelData.refs.length > 1 ? " +" + (commit.modelData.refs.length - 1) : "")
              color: card.accent
              elide: Text.ElideLeft
              Layout.maximumWidth: card.width * 0.3
            }
            QQC.Label { Layout.fillWidth: true; elide: Text.ElideRight; textFormat: Text.PlainText; text: commit.modelData.subject }
            QQC.Label {
              color: Kirigami.Theme.disabledTextColor
              textFormat: Text.PlainText
              text: commit.modelData.author + (commit.modelData.time > 0 ? " \u00b7 " + Model.ago((host.now - commit.modelData.time * 1000) / 1000) : "")
            }
          }
          onClicked: card.show(Model.noticeArgs("graph", card.repo.path))
        }
      }

      // Changes
      ColumnLayout {
        spacing: Kirigami.Units.smallSpacing
        ListView {
          Layout.fillWidth: true
          Layout.fillHeight: true
          clip: true
          model: card.flat()
          delegate: QQC.ItemDelegate {
            id: row
            required property var modelData
            width: ListView.view.width
            enabled: true
            function showMenu() { if (!row.modelData.header) card.menu(Model.fileMenu(row.modelData.file, card.repo)) }
            TapHandler { acceptedButtons: Qt.RightButton; onTapped: row.showMenu() }
            Keys.onMenuPressed: showMenu()
            contentItem: RowLayout {
              QQC.Label {
                Layout.fillWidth: true
                elide: Text.ElideMiddle
                font.bold: row.modelData.header
                textFormat: Text.PlainText
                text: row.modelData.header ? row.modelData.label + "  " + row.modelData.count : row.modelData.file.status + "  " + row.modelData.file.path
              }
              QQC.Button {
                visible: row.modelData.header && (row.modelData.key === "staged" || row.modelData.key === "changed" || row.modelData.key === "untracked")
                text: row.modelData.key === "staged" ? Model.tr("Unstage all") : Model.tr("Stage all")
                onClicked: card.run(Model.stageArgs(card.repo.path, "", row.modelData.key !== "staged"))
              }
              QQC.Button {
                visible: !row.modelData.header
                text: !row.modelData.header && row.modelData.file.group === "staged" ? Model.tr("Unstage") : Model.tr("Stage")
                onClicked: if (!row.modelData.header) card.run(Model.stageArgs(card.repo.path, row.modelData.file.path, row.modelData.file.group !== "staged"))
              }
            }
            onClicked: if (!row.modelData.header) card.show(Model.noticeArgs("changes", card.repo.path))
          }
        }
        RowLayout {
          Layout.fillWidth: true
          QQC.TextField {
            id: message
            Layout.fillWidth: true
            placeholderText: Model.tr("Commit message")
            onAccepted: send.clicked()
          }
          QQC.Button {
            id: send
            text: Model.tr("Commit")
            readonly property string why: Model.commitReason(card.repo, message.text, card.amend)
            enabled: why === ""
            QQC.ToolTip.visible: hovered && why !== ""
            QQC.ToolTip.text: why
            onClicked: {
              if (why !== "") return
              card.run(Model.commitArgs(card.repo.path, message.text, card.amend))
              message.text = ""
              card.amend = false
            }
          }
        }
        QQC.CheckBox {
          text: card.repo && card.repo.headHash ? Model.tr("Amend {hash}", { hash: card.repo.headHash.slice(0, 7) }) : Model.tr("Amend")
          checked: card.amend
          onToggled: card.amend = checked
        }
        QQC.Label {
          Layout.fillWidth: true
          visible: !!card.repo && !!card.repo.failure
          wrapMode: Text.Wrap
          color: Kirigami.Theme.negativeTextColor
          textFormat: Text.PlainText
          text: card.repo && card.repo.failure ? card.repo.failure : ""
        }
      }

      // Pulls
      ListView {
        clip: true
        model: card.feed ? card.feed.pulls : []
        delegate: QQC.ItemDelegate {
          id: pull
          required property var modelData
          width: ListView.view.width
          function showMenu() { card.menu(Model.pullMenu(pull.modelData)) }
          TapHandler { acceptedButtons: Qt.RightButton; onTapped: pull.showMenu() }
          Keys.onMenuPressed: showMenu()
          contentItem: RowLayout {
            QQC.Label { textFormat: Text.PlainText; color: Kirigami.Theme.disabledTextColor; text: "#" + pull.modelData.number }
            QQC.Label { Layout.fillWidth: true; elide: Text.ElideRight; textFormat: Text.PlainText; text: pull.modelData.title }
            QQC.Label { textFormat: Text.PlainText; color: Kirigami.Theme.disabledTextColor; text: pull.modelData.repo.split("/").pop() }
          }
          onClicked: if (pull.modelData.url.indexOf("https://") === 0) card.show(Model.noticeArgs("pull", pull.modelData.url))
        }
      }

      // Inbox
      ListView {
        clip: true
        model: card.feed ? card.feed.threads : []
        delegate: QQC.ItemDelegate {
          id: thread
          required property var modelData
          width: ListView.view.width
          function showMenu() { card.menu(Model.threadMenu(thread.modelData)) }
          TapHandler { acceptedButtons: Qt.RightButton; onTapped: thread.showMenu() }
          Keys.onMenuPressed: showMenu()
          contentItem: RowLayout {
            ColumnLayout {
              Layout.fillWidth: true
              spacing: 0
              QQC.Label { Layout.fillWidth: true; elide: Text.ElideRight; font.bold: thread.modelData.unread; textFormat: Text.PlainText; text: thread.modelData.title }
              QQC.Label { color: Kirigami.Theme.disabledTextColor; textFormat: Text.PlainText; text: thread.modelData.repo + " \u00b7 " + thread.modelData.reason.replace(/_/g, " ") }
            }
            QQC.Button { text: Model.tr("Done"); onClicked: card.run(Model.threadArgs(thread.modelData.id, false)) }
            QQC.Button { text: Model.tr("Mute"); onClicked: card.run(Model.threadArgs(thread.modelData.id, true)) }
          }
          onClicked: if (thread.modelData.url.indexOf("https://") === 0) card.show(Model.noticeArgs("web", thread.modelData.url))
        }
      }
    }
  }
}
