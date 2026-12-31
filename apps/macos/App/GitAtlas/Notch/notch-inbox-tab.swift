import GitAtlasKit
import SwiftUI

// The notifications, unread or all, newest first. Done is a button on the row; Return opens the thread on GitHub.
struct NotchInboxTab: View {
  @Environment(AppModel.self) private var app
  @AppStorage(StoreKey.notchInboxAll, store: AppDefaults.store) private var showAll = false

  private var items: [GithubNotification] { app.github.threads(showAll ? .all : .unread, on: app.pages, from: app.github.shownInbox).sorted { $0.updatedAt > $1.updatedAt } }

  var body: some View {
    VStack(spacing: 0) {
      Picker("Show", selection: $showAll) {
        Text("Unread \(app.github.threads(.unread, on: app.pages, from: app.github.shownInbox).count)").tag(false)
        Text("All notifications").tag(true)
      }
      .pickerStyle(.segmented).labelsHidden().controlSize(.small).frame(width: 230)
      .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 12).padding(.vertical, 6)
      list
    }
  }

  private var list: some View {
    let items = items
    return ScrollView {
      LazyVStack(spacing: 0) {
        ForEach(items) { item in
          NotchInboxRow(item: item, reason: app.github.reasonLabel(item), selected: app.pages.selectedThread == item.id) { Task { await app.github.markDone([item.id]) } }
            .onTapGesture(count: 2) { app.github.open(item) }
            .onTapGesture { app.pages.selectedThread = item.id }
            .help("\(item.title)\n\(item.repo), \(app.github.reasonLabel(item)). Click to select, double click to open on GitHub.")
            .contextMenu {
              Button("Open on GitHub") { app.github.open(item) }
              Divider()
              Button("Done") { Task { await app.github.markDone([item.id]) } }
              Button("Mute") { Task { await app.github.markDone([item.id], mute: true) } }
              Divider()
              Button("Copy Link") { copyText(item.webUrl) }
            }
        }
        if items.isEmpty { Text(app.github.inboxLoaded ? (showAll ? "No notifications." : "Nothing unread.") : "Reading your notifications…").foregroundStyle(Theme.secondary).padding(14) }
      }
    }
    .scrollIndicators(.never)
    .focusable().focusEffectDisabled()
    .onKeyPress(.downArrow) { move(1, items) }
    .onKeyPress(.upArrow) { move(-1, items) }
    .onKeyPress(.return) { if let item = app.github.thread(id: app.pages.selectedThread) { app.github.open(item) }; return .handled }
  }

  private func move(_ step: Int, _ items: [GithubNotification]) -> KeyPress.Result {
    guard let index = items.firstIndex(where: { $0.id == app.pages.selectedThread }) else { app.pages.selectedThread = items.first?.id; return .handled }
    if items.indices.contains(index + step) { app.pages.selectedThread = items[index + step].id }
    return .handled
  }
}

private struct NotchInboxRow: View {
  let item: GithubNotification
  let reason: String
  let selected: Bool
  let done: () -> Void
  @State private var hovering = false

  var body: some View {
    HStack(spacing: 8) {
      Circle().fill(item.unread ? Theme.accent : .clear).frame(width: 7, height: 7)
      Image(systemName: symbol).foregroundStyle(Theme.muted).frame(width: 16)
      Text(item.title).lineLimit(1).frame(maxWidth: .infinity, alignment: .leading)
      Text(item.repo.split(separator: "/").last.map(String.init) ?? item.repo).font(Theme.small).foregroundStyle(Theme.dim).lineLimit(1).frame(width: 90, alignment: .leading)
      Text(reason).font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1).frame(width: 110, alignment: .leading)
      Text(Format.age(item.updatedAt)).font(Theme.small).foregroundStyle(Theme.faint).lineLimit(1).frame(width: 64, alignment: .trailing)
      Button(action: done) { Image(systemName: "checkmark").font(.system(size: 10, weight: .bold)).frame(width: 22, height: 22).glassEffect(.regular.interactive(), in: Circle()) }.accessibilityLabel("Mark done")
        .buttonStyle(.plain).help("Mark as done").opacity(hovering || selected ? 1 : 0.55)
    }
    .padding(.horizontal, 12).frame(height: 28)
    .background(selected ? Theme.rowSelected : (hovering ? Theme.hover : .clear))
    .overlay(alignment: .leading) { if selected { Theme.accent.frame(width: 2) } }
    .contentShape(Rectangle())
    .onHover { hovering = $0 }
  }

  private var symbol: String {
    switch item.subjectType {
    case "PullRequest": "arrow.triangle.pull"
    case "Issue": "circle.dotted"
    case "CheckSuite": "checkmark.circle"
    case "Commit": "smallcircle.filled.circle"
    default: "bell"
    }
  }
}
