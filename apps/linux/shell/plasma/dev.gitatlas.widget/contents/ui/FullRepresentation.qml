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
  // What git is stopped in, in the repository shown; the pills of what is going on, without that stopped operation (the block says all of it);
  // and the details of the most urgent of them.
  readonly property var operation: Model.operationView(feed, repo)
  readonly property var pills: feed ? feed.activities.filter(function (item) { return !(item.kind === "operation" && operation && repo && item.repoPath === repo.path) }) : []
  readonly property var lead: Model.leadView(pills)
  readonly property var changeRows: flat()
  readonly property var keys: ({
    "Graph": Model.tr("\u2191\u2193 move \u00b7 Return open in Git Atlas \u00b7 . menu \u00b7 h l tabs \u00b7 r repository \u00b7 Esc close"),
    "Changes": Model.tr("\u2191\u2193 move \u00b7 Space stage \u00b7 a all \u00b7 c commit \u00b7 Return open \u00b7 . menu \u00b7 h l tabs \u00b7 Esc close"),
    "Pulls": Model.tr("\u2191\u2193 move \u00b7 Return open \u00b7 . menu \u00b7 h l tabs \u00b7 Esc close"),
    "Inbox": Model.tr("\u2191\u2193 move \u00b7 Return open \u00b7 d done \u00b7 m mute \u00b7 . menu \u00b7 h l tabs \u00b7 Esc close")
  })
  readonly property var list: tab === "Graph" ? graphList : tab === "Changes" ? changesList : tab === "Pulls" ? pullsList : inboxList
  // What an empty tab says, as the lists of the Omarchy widget do.
  readonly property string emptyText: {
    if (away) return ""
    if (tab === "Graph") return !repo ? Model.tr("No repository is open in Git Atlas") : repo.commits.length === 0 ? Model.tr("No commits yet") : ""
    if (tab === "Changes") return !repo ? Model.tr("No repository is open in Git Atlas") : changeRows.length === 0 ? Model.tr("Nothing changed") : ""
    if (tab === "Pulls") return feed.pulls.length > 0 ? "" : (feed.signedIn ? Model.tr("No pull requests need you") : Model.tr("Sign in to GitHub in Git Atlas"))
    return feed.threads.length > 0 ? "" : (feed.signedIn ? Model.tr("Nothing unread") : Model.tr("Sign in to GitHub in Git Atlas"))
  }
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
  // The lists keep their room when a block shows above the tabs: the popup grows by the height of the blocks, up to a limit.
  Layout.minimumHeight: Math.min(Kirigami.Units.gridUnit * 43, Kirigami.Units.gridUnit * 28 + operationBlock.implicitHeight + leadBlock.implicitHeight + (operationBlock.visible ? px(8) : 0) + (leadBlock.visible ? px(8) : 0))
  implicitWidth: Layout.minimumWidth
  implicitHeight: Layout.minimumHeight

  function cycleTab(step) {
    var at = Model.TABS.indexOf(tab)
    tab = Model.TABS[(at + step + Model.TABS.length) % Model.TABS.length]
  }
  function nextRepo() {
    if (!feed || feed.repos.length < 2) return
    var at = 0
    for (var i = 0; i < feed.repos.length; i++) if (repo && feed.repos[i].path === repo.path) at = i
    repoPath = feed.repos[(at + 1) % feed.repos.length].path
  }
  // The cursor of the tab on show moves over its rows, and over the files, not the headings, in the Changes tab.
  function move(step) {
    var count = list.count
    if (count === 0) return
    var at = list.currentIndex
    for (var next = at + step; next >= 0 && next < count; next += step) {
      if (tab === "Changes" && changeRows[next].header) continue
      list.currentIndex = next
      return
    }
    if (tab === "Changes" && changeRows[at] && changeRows[at].header) for (var first = 0; first < count; first++) if (!changeRows[first].header) { list.currentIndex = first; return }
  }
  function current() { return list.currentItem }
  function toggleCurrent() {
    var item = current()
    if (tab !== "Changes" || !item || item.modelData.header) return
    run(Model.stageArgs(repo.path, item.modelData.file.path, item.modelData.file.group !== "staged"))
  }
  function stageAll(on) { if (repo && tab === "Changes") run(Model.stageArgs(repo.path, "", on)) }
  function doneCurrent(mute) {
    var item = current()
    if (tab === "Inbox" && item) run(Model.threadArgs(item.modelData.id, mute))
  }
  function openCurrent() { var item = current(); if (item) item.clicked() }
  function menuOfCurrent() { var item = current(); if (item && item.showMenu) item.showMenu() }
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

  // The keys of the card, as the Omarchy widget has them: they act on the tab on show, and a field that has the focus keeps its own.
  focus: true
  Connections {
    target: card.host
    function onExpandedChanged() { if (card.host.expanded) card.forceActiveFocus() }
  }
  Keys.onPressed: function (event) {
    if (card.away || (event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))) return
    var text = event.text
    event.accepted = true
    if (event.key === Qt.Key_Down) move(1)
    else if (event.key === Qt.Key_Up) move(-1)
    else if (event.key === Qt.Key_Right || text === "l") cycleTab(1)
    else if (event.key === Qt.Key_Left || text === "h") cycleTab(-1)
    else if (event.key === Qt.Key_Tab) cycleTab(1)
    else if (event.key === Qt.Key_Backtab) cycleTab(-1)
    else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || text === "o") openCurrent()
    else if (event.key === Qt.Key_Space) toggleCurrent()
    else if (event.key === Qt.Key_Menu || text === ".") menuOfCurrent()
    else if (text >= "1" && text <= "4") tab = Model.TABS[Number(text) - 1]
    else if (text === "c") { tab = "Changes"; message.forceActiveFocus() }
    else if (text === "a") stageAll(true)
    else if (text === "A") stageAll(false)
    else if (text === "d") doneCurrent(false)
    else if (text === "m") doneCurrent(true)
    else if (text === "r") nextRepo()
    else event.accepted = false
  }

  ColumnLayout {
    anchors.fill: parent
    anchors.margins: Kirigami.Units.smallSpacing
    spacing: Kirigami.Units.smallSpacing

    RowLayout {
      id: header
      Layout.fillWidth: true
      spacing: card.px(8)
      readonly property bool several: !card.away && !!card.feed && card.feed.repos.length > 1
      // The chip keeps to the room the hint and the menu leave, the hint gives way before the chip does.
      Chip {
        id: repoChip
        icon: "app"
        clickable: true
        tint: card.away ? card.dim : card.accent
        text: card.away ? "Git Atlas" : (card.repo ? card.repo.name + (card.repo.branch ? " \u00b7 " + card.repo.branch : "") : "Git Atlas")
        tip: header.several ? Model.tr("Show the next repository (r)") : ""
        Layout.maximumWidth: Math.max(card.px(80), card.width - menuChip.width - header.spacing - 2 * Kirigami.Units.smallSpacing)
        onClicked: card.nextRepo()
      }
      Text {
        id: hint
        visible: header.several && repoChip.implicitWidth + header.spacing + implicitWidth + header.spacing + menuChip.width <= card.width - 2 * Kirigami.Units.smallSpacing
        textFormat: Text.PlainText
        text: card.feed ? Model.tr("{count} repositories \u00b7 r switches", { count: card.feed.repos.length }) : ""
        color: Qt.darker(card.fg, 2.1)
        font.pixelSize: card.px(12)
      }
      Item { Layout.fillWidth: true }
      Chip {
        id: menuChip
        icon: "more"
        clickable: true
        tint: card.dim
        strong: options.visible
        tip: options.visible ? "" : Model.tr("Options")
        onClicked: options.popup(menuChip, 0, menuChip.height + card.px(4))
      }
      QQC.Menu {
        id: options
        QQC.MenuItem { text: Model.tr("Settings"); onTriggered: card.show(Model.plainArgs("open-settings")) }
        QQC.MenuItem { text: Model.tr("Open Repository\u2026"); onTriggered: card.show(Model.plainArgs("open-repository")) }
        QQC.MenuItem { text: Model.tr("Open Git Atlas"); onTriggered: card.show(Model.startArgs()) }
        QQC.MenuItem { text: Model.tr("Quit Git Atlas"); onTriggered: card.run(Model.plainArgs("quit")) }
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
      model: card.away ? [] : card.pills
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

    OperationBlock {
      id: operationBlock
      Layout.fillWidth: true
      view: card.away ? null : card.operation
      onContinueRequested: card.run(Model.continueArgs(card.operation.repoPath))
      onAbortRequested: card.show(Model.abortArgs(card.operation.repoPath))
    }
    ActivityBlock {
      id: leadBlock
      Layout.fillWidth: true
      view: card.away ? null : card.lead
      onOpened: function (argv) { card.show(argv) }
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

    Item {
      visible: !card.away
      Layout.fillWidth: true
      Layout.fillHeight: true
      QQC.Label {
        z: 1
        visible: card.emptyText !== ""
        anchors.horizontalCenter: parent.horizontalCenter
        y: card.px(40)
        textFormat: Text.PlainText
        text: card.emptyText
        color: card.dim
      }
    StackLayout {
      anchors.fill: parent
      currentIndex: Model.TABS.indexOf(card.tab)

      // Graph
      ListView {
        id: graphList
        clip: true
        model: card.repo ? card.repo.commits : []
        delegate: QQC.ItemDelegate {
          id: commit
          required property var modelData
          width: ListView.view.width
          highlighted: ListView.isCurrentItem
          // The cursor and the hover are a faint wash and a line, not the accent bar of the style: the text keeps its colour and its contrast.
          background: Rectangle {
            radius: card.px(6)
            color: parent.highlighted ? card.lift : (parent.hovered ? card.wash : "transparent")
            border.width: parent.highlighted ? 1 : 0
            border.color: card.line
          }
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
        spacing: card.px(6)
        ListView {
          id: changesList
          Layout.fillWidth: true
          Layout.fillHeight: true
          clip: true
          model: card.changeRows
          // The cursor starts on a file, not on a heading.
          onModelChanged: Qt.callLater(function () { if (card.changeRows.length > 0 && card.changeRows[Math.max(0, currentIndex)].header) card.move(1) })
          delegate: QQC.ItemDelegate {
            id: row
            required property var modelData
            readonly property bool header: modelData.header
            readonly property var file: modelData.file
            width: ListView.view.width
            highlighted: ListView.isCurrentItem
            // The cursor and the hover are a faint wash and a line, not the accent bar of the style: the text keeps its colour and its contrast.
            background: Rectangle {
              radius: card.px(6)
              color: parent.highlighted ? card.lift : (parent.hovered ? card.wash : "transparent")
              border.width: parent.highlighted ? 1 : 0
              border.color: card.line
            }
            topPadding: 0
            bottomPadding: 0
            implicitHeight: card.px(header ? 28 : 26)
            function showMenu() { if (!row.modelData.header) card.menu(Model.fileMenu(row.modelData.file, card.repo)) }
            TapHandler { acceptedButtons: Qt.RightButton; onTapped: row.showMenu() }
            Keys.onMenuPressed: showMenu()
            contentItem: RowLayout {
              spacing: card.px(8)
              // A heading: the group, in capitals, with how many, and the chip to stage or unstage them all.
              QQC.Label {
                visible: row.header
                textFormat: Text.PlainText
                text: row.header ? row.modelData.label.toUpperCase() : ""
                color: card.dim
                font.bold: true
                font.letterSpacing: 1
                font.pixelSize: card.px(12)
              }
              QQC.Label {
                visible: row.header
                textFormat: Text.PlainText
                text: row.header ? String(row.modelData.count) : ""
                color: Qt.darker(card.fg, 2.1)
                font.pixelSize: card.px(12)
              }
              Item { visible: row.header; Layout.fillWidth: true }
              Chip {
                visible: row.header && (row.modelData.key === "staged" || row.modelData.key === "changed" || row.modelData.key === "untracked")
                clickable: true
                text: row.header && row.modelData.key === "staged" ? Model.tr("Unstage all") : Model.tr("Stage all")
                onClicked: card.run(Model.stageArgs(card.repo.path, "", row.modelData.key !== "staged"))
              }
              // A file: its status in a colour, its path, the lines added and removed, and the chip to stage or unstage it.
              QQC.Label {
                visible: !row.header
                Layout.preferredWidth: card.px(14)
                textFormat: Text.PlainText
                text: row.header ? "" : row.file.status
                font.bold: true
                color: row.header ? card.dim : (row.file.group === "conflicted" || row.file.status === "D" ? card.tint("alert")
                  : (row.file.status === "A" || row.file.status === "?" ? card.tint("success") : card.tint("running")))
              }
              QQC.Label {
                visible: !row.header
                Layout.fillWidth: true
                elide: Text.ElideMiddle
                textFormat: Text.PlainText
                text: row.header ? "" : row.file.path
              }
              QQC.Label {
                visible: !row.header && row.file.additions > 0
                textFormat: Text.PlainText
                text: row.header ? "" : "+" + row.file.additions
                color: card.tint("success")
                font.pixelSize: card.px(12)
              }
              QQC.Label {
                visible: !row.header && row.file.deletions > 0
                textFormat: Text.PlainText
                text: row.header ? "" : "\u2212" + row.file.deletions
                color: card.tint("alert")
                font.pixelSize: card.px(12)
              }
              Chip {
                visible: !row.header
                clickable: true
                text: !row.header && row.file.group === "staged" ? Model.tr("Unstage") : Model.tr("Stage")
                onClicked: if (!row.header) card.run(Model.stageArgs(card.repo.path, row.file.path, row.file.group !== "staged"))
              }
            }
            onClicked: if (!row.header) card.show(Model.noticeArgs("changes", card.repo.path))
          }
        }
        RowLayout {
          Layout.fillWidth: true
          spacing: card.px(8)
          QQC.TextField {
            id: message
            Layout.fillWidth: true
            placeholderText: card.amend ? Model.tr("Keep the message, or write a new one") : Model.tr("Commit message")
            maximumLength: 2000
            onAccepted: send.clicked()
            Keys.onEscapePressed: card.forceActiveFocus()
          }
          QQC.Button {
            id: send
            text: card.amend ? Model.tr("Amend") : Model.tr("Commit")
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
        RowLayout {
          Layout.fillWidth: true
          spacing: card.px(10)
          Chip {
            id: amendChip
            clickable: true
            strong: card.amend
            tint: card.accent
            text: card.repo && card.repo.headHash ? Model.tr("Amend {hash}", { hash: card.repo.headHash.slice(0, 7) }) : Model.tr("Amend")
            onClicked: card.amend = !card.amend
          }
          QQC.Label {
            Layout.fillWidth: true
            elide: Text.ElideRight
            textFormat: Text.PlainText
            text: card.repo && card.repo.failure ? card.repo.failure : (message.text.trim() === "" && !card.amend ? "" : send.why)
            color: card.repo && card.repo.failure ? card.tint("alert") : card.dim
          }
        }
      }

      // Pulls
      ListView {
        id: pullsList
        clip: true
        model: card.feed ? card.feed.pulls : []
        delegate: QQC.ItemDelegate {
          id: pull
          required property var modelData
          width: ListView.view.width
          highlighted: ListView.isCurrentItem
          // The cursor and the hover are a faint wash and a line, not the accent bar of the style: the text keeps its colour and its contrast.
          background: Rectangle {
            radius: card.px(6)
            color: parent.highlighted ? card.lift : (parent.hovered ? card.wash : "transparent")
            border.width: parent.highlighted ? 1 : 0
            border.color: card.line
          }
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
        id: inboxList
        clip: true
        model: card.feed ? card.feed.threads : []
        delegate: QQC.ItemDelegate {
          id: thread
          required property var modelData
          width: ListView.view.width
          highlighted: ListView.isCurrentItem
          // The cursor and the hover are a faint wash and a line, not the accent bar of the style: the text keeps its colour and its contrast.
          background: Rectangle {
            radius: card.px(6)
            color: parent.highlighted ? card.lift : (parent.hovered ? card.wash : "transparent")
            border.width: parent.highlighted ? 1 : 0
            border.color: card.line
          }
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
            Chip { icon: "check"; clickable: true; text: Model.tr("Done"); tip: Model.tr("Mark this thread as done (d)"); onClicked: card.run(Model.threadArgs(thread.modelData.id, false)) }
            Chip { icon: "mute"; clickable: true; text: Model.tr("Mute"); tip: Model.tr("Mute this thread (m)"); onClicked: card.run(Model.threadArgs(thread.modelData.id, true)) }
          }
          onClicked: if (thread.modelData.url.indexOf("https://") === 0) card.show(Model.noticeArgs("web", thread.modelData.url))
        }
      }
    }
    }

    // The keys of the tab on show, as Hints.qml of the Omarchy widget.
    QQC.Label {
      Layout.fillWidth: true
      elide: Text.ElideRight
      textFormat: Text.PlainText
      color: Qt.darker(card.fg, 2.1)
      font.pixelSize: card.px(12)
      text: card.away ? Model.tr("Esc close") : card.keys[card.tab]
    }
  }
}
