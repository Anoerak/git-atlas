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
  // The tones of Tones.qml of the Omarchy widget, from the Plasma theme.
  readonly property color fg: Kirigami.Theme.textColor
  readonly property color dim: Qt.darker(fg, 1.45)
  readonly property color line: Qt.rgba(fg.r, fg.g, fg.b, 0.16)
  readonly property color wash: Qt.rgba(fg.r, fg.g, fg.b, 0.06)
  readonly property color lift: Qt.rgba(fg.r, fg.g, fg.b, 0.10)
  function tint(name) {
    return name === "alert" ? Kirigami.Theme.negativeTextColor : name === "running" ? Kirigami.Theme.neutralTextColor
      : name === "success" ? Kirigami.Theme.positiveTextColor : accent
  }
  // The lines of the graph run in a gutter of as many columns as the newest commits use, six at most (as GraphList.qml of the Omarchy widget).
  function px(n) { return Math.round(n * Kirigami.Units.gridUnit / 18) }
  readonly property real lane: px(11)
  readonly property int columns: {
    var most = 0
    var commits = repo ? repo.commits : []
    for (var i = 0; i < commits.length; i++) {
      most = Math.max(most, commits[i].column)
      for (var j = 0; j < commits[i].lanes.length; j++) most = Math.max(most, commits[i].lanes[j].from, commits[i].lanes[j].to)
    }
    return Math.min(most, 5) + 1
  }
  readonly property real gutter: columns * lane + px(10)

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
      delegate: Rectangle {
        id: pill
        required property var modelData
        readonly property color tone: card.tint(modelData.tint)
        readonly property var tips: Model.activityTips(modelData)
        Layout.fillWidth: true
        implicitHeight: card.px(30)
        radius: card.px(8)
        color: card.wash
        border.width: 1
        border.color: modelData.tint === "alert" ? Qt.rgba(tone.r, tone.g, tone.b, 0.5) : card.line

        Row {
          anchors.verticalCenter: parent.verticalCenter
          anchors.left: parent.left
          anchors.right: parent.right
          anchors.margins: card.px(10)
          spacing: card.px(6)
          Icon {
            id: pillIcon
            anchors.verticalCenter: parent.verticalCenter
            name: pill.modelData.icon
            size: card.px(14)
            color: pill.tone
            Tip { text: pill.tips.icon }
          }
          Text {
            id: pillCount
            visible: pill.modelData.count !== ""
            anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            text: pill.modelData.count
            color: pill.tone
            font.bold: true
            Tip { text: pill.tips.count }
          }
          Text {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - pillIcon.width - (pillCount.visible ? pillCount.width + parent.spacing : 0) - parent.spacing
            elide: Text.ElideRight
            textFormat: Text.PlainText
            text: pill.modelData.title + (pill.modelData.subtitle ? " \u00b7 " + pill.modelData.subtitle : "")
            color: card.fg
            Tip { text: pill.tips.text }
          }
        }
        TapHandler { onTapped: card.show(Model.activityArgs(pill.modelData)) }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
      }
    }

    Row {
      id: tabs
      Layout.fillWidth: true
      visible: !card.away
      spacing: card.px(4)
      Repeater {
        model: Model.TABS
        delegate: Rectangle {
          id: tabItem
          required property string modelData
          readonly property bool on: card.tab === modelData
          readonly property int badge: Model.badge(card.feed, modelData, card.repo)
          height: card.px(28)
          width: tabLabel.implicitWidth + (badge > 0 ? tabBadge.width + card.px(6) : 0) + card.px(22)
          radius: card.px(6)
          color: on ? card.lift : (tabHover.hovered ? card.wash : "transparent")
          border.width: on ? 1 : 0
          border.color: card.line

          Row {
            anchors.centerIn: parent
            spacing: card.px(6)
            Text {
              id: tabLabel
              textFormat: Text.PlainText
              text: Model.tabLabel(tabItem.modelData)
              color: tabItem.on ? card.fg : card.dim
              font.bold: tabItem.on
            }
            Rectangle {
              id: tabBadge
              visible: tabItem.badge > 0
              anchors.verticalCenter: parent.verticalCenter
              height: card.px(16)
              width: Math.max(height, badgeText.implicitWidth + card.px(8))
              radius: height / 2
              color: card.accent
              Text {
                id: badgeText
                anchors.centerIn: parent
                textFormat: Text.PlainText
                text: tabItem.badge > 99 ? "99+" : String(tabItem.badge)
                color: Kirigami.Theme.backgroundColor
                font.bold: true
                font.pixelSize: Math.round(parent.height * 0.7)
              }
            }
          }
          HoverHandler { id: tabHover; cursorShape: Qt.PointingHandCursor }
          TapHandler { onTapped: card.tab = tabItem.modelData }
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
          topPadding: 0
          bottomPadding: 0
          leftPadding: 0
          implicitHeight: card.px(32)
          // What the subject and the author are, in words, made when the row is.
          readonly property var tips: Model.commitTips(commit.modelData, Date.now())
          function showMenu() { card.menu(Model.commitMenu(commit.modelData, card.repo)) }
          TapHandler { acceptedButtons: Qt.RightButton; onTapped: commit.showMenu() }
          Keys.onMenuPressed: showMenu()
          contentItem: RowLayout {
            Canvas {
              Layout.preferredWidth: card.gutter
              Layout.fillHeight: true
              onWidthChanged: requestPaint()
              onHeightChanged: requestPaint()
              Component.onCompleted: requestPaint()
              onPaint: {
                var ctx = getContext("2d")
                ctx.reset()
                var h = height, mid = h / 2, w = card.lane
                function x(column) { return card.px(5) + Math.min(column, 5) * w + w / 2 }
                function tone(color) { return card.lanes[Math.abs(color) % card.lanes.length] }
                ctx.lineWidth = 1.5
                ctx.lineCap = "round"
                var segs = commit.modelData.lanes
                var node = x(commit.modelData.column)
                for (var i = 0; i < segs.length; i++) {
                  var seg = segs[i], a = x(seg.from), b = x(seg.to)
                  ctx.strokeStyle = tone(seg.color)
                  ctx.setLineDash(seg.dashed ? [3, 3] : [])
                  ctx.beginPath()
                  if (seg.kind === 0) { ctx.moveTo(a, 0); ctx.lineTo(a, h) }
                  else if (seg.kind === 1) {
                    ctx.moveTo(a, 0)
                    if (a === b) ctx.lineTo(a, mid); else ctx.bezierCurveTo(a, mid, node, 0, node, mid)
                  } else {
                    ctx.moveTo(a, mid)
                    if (a === b) ctx.lineTo(a, h); else ctx.bezierCurveTo(a, h, b, mid, b, h)
                  }
                  ctx.stroke()
                }
                ctx.setLineDash([])
                ctx.beginPath()
                ctx.arc(node, mid, commit.modelData.merge ? 3.5 : 4, 0, Math.PI * 2)
                if (commit.modelData.merge) {
                  ctx.fillStyle = Kirigami.Theme.backgroundColor; ctx.fill()
                  ctx.lineWidth = 2; ctx.strokeStyle = tone(commit.modelData.color); ctx.stroke()
                } else {
                  ctx.fillStyle = tone(commit.modelData.color); ctx.fill()
                }
              }
            }
            Chip {
              visible: commit.modelData.refs.length > 0
              text: commit.modelData.refs.length > 0 ? commit.modelData.refs[0] : ""
              tip: text
              tint: card.accent
              Layout.maximumWidth: Math.floor(card.width * 0.38)
            }
            Chip {
              visible: commit.modelData.refs.length > 1
              text: "+" + (commit.modelData.refs.length - 1)
              tip: commit.modelData.refs.slice(1).join("\n")
              tint: card.dim
            }
            QQC.Label { Layout.fillWidth: true; elide: Text.ElideRight; textFormat: Text.PlainText; text: commit.modelData.subject; Tip { text: commit.tips.subject } }
            QQC.Label {
              color: Kirigami.Theme.disabledTextColor
              textFormat: Text.PlainText
              text: commit.modelData.author + (commit.modelData.time > 0 ? " \u00b7 " + Model.ago((host.now - commit.modelData.time * 1000) / 1000) : "")
              Tip { text: commit.tips.meta }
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
          // What each part is, in words, made when the row is.
          readonly property var tips: Model.pullTips(pull.modelData, Date.now())
          contentItem: RowLayout {
            spacing: card.px(8)
            Item {
              Layout.preferredWidth: card.px(22)
              Layout.preferredHeight: card.px(22)
              Icon {
                anchors.centerIn: parent
                name: Model.checksIcon(pull.modelData.checks)
                size: card.px(13)
                color: pull.modelData.checks === "failure" ? card.tint("alert") : pull.modelData.checks === "pending" ? card.tint("running")
                  : pull.modelData.checks === "success" ? card.tint("success") : card.dim
              }
              Tip { text: pull.tips.checks }
            }
            QQC.Label { textFormat: Text.PlainText; text: "#" + pull.modelData.number; Tip { text: pull.tips.number } }
            QQC.Label { Layout.fillWidth: true; elide: Text.ElideRight; textFormat: Text.PlainText; text: pull.modelData.title; Tip { text: pull.tips.title } }
            QQC.Label {
              color: card.dim
              textFormat: Text.PlainText
              text: pull.modelData.repo.split("/").pop() + (pull.modelData.author ? " \u00b7 " + pull.modelData.author : "")
              Tip { text: pull.tips.meta }
            }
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
          readonly property var tips: Model.threadTips(thread.modelData, Date.now())
          contentItem: RowLayout {
            spacing: card.px(8)
            Item {
              Layout.preferredWidth: card.px(14)
              Layout.preferredHeight: card.px(22)
              Rectangle {
                anchors.centerIn: parent
                width: card.px(7)
                height: width
                radius: width / 2
                color: thread.modelData.unread ? card.accent : "transparent"
              }
              Tip { text: thread.tips.dot }
            }
            ColumnLayout {
              Layout.fillWidth: true
              spacing: 0
              QQC.Label {
                Layout.fillWidth: true
                elide: Text.ElideRight
                font.bold: thread.modelData.unread
                textFormat: Text.PlainText
                text: thread.modelData.title
                Tip { text: thread.tips.title }
              }
              QQC.Label {
                Layout.fillWidth: true
                elide: Text.ElideRight
                color: card.dim
                textFormat: Text.PlainText
                text: thread.modelData.repo + " \u00b7 " + thread.modelData.reason.replace(/_/g, " ")
                Tip { text: thread.tips.meta }
              }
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
