import SwiftUI
import WidgetKit

public struct InboxMediumView: View {
  var snapshot: WidgetSnapshot
  var now: Date
  public init(snapshot: WidgetSnapshot, now: Date) { self.snapshot = snapshot; self.now = now }

  public var body: some View {
    if !snapshot.signedIn {
      WidgetEmpty(symbol: "person.crop.circle.badge.questionmark", title: String(localized: "Not signed in", bundle: .module), detail: String(localized: "Open Git Atlas to sign in to GitHub.", bundle: .module))
    } else {
      VStack(alignment: .leading, spacing: 5) {
        WidgetHeader(symbol: "tray", title: String(localized: "Inbox", bundle: .module), trailing: updatedShort(snapshot, now: now))
        HStack(spacing: 5) {
          Text("\(snapshot.inbox.unread) unread", bundle: .module).fontWeight(.semibold)
          if snapshot.inbox.reviewRequested > 0 { Text("·").foregroundStyle(.secondary); Text("\(snapshot.inbox.reviewRequested) review requested", bundle: .module) }
          if snapshot.inbox.ciFailures > 0 { Text("·").foregroundStyle(.secondary); Text("\(snapshot.inbox.ciFailures) CI failures", bundle: .module).foregroundStyle(WidgetInk.failing) }
        }.font(.system(size: 11.5)).lineLimit(1)
        if snapshot.threads.isEmpty {
          Text("Nothing unread.", bundle: .module).font(.system(size: 12)).foregroundStyle(.secondary).padding(.top, 4)
        } else {
          VStack(alignment: .leading, spacing: 5) {
            ForEach(snapshot.threads.prefix(4)) { thread in
              WidgetLink(URL(string: "gitatlas://inbox")!) {
                HStack(spacing: 5) {
                  Circle().fill(WidgetInk.unread).frame(width: 6, height: 6).widgetAccentable()
                  Image(systemName: threadSymbol(thread.subjectType)).foregroundStyle(.secondary).frame(width: 13)
                  Text(shortRepoName(thread.repo)).foregroundStyle(.secondary).lineLimit(1).frame(width: 78, alignment: .leading)
                  Text(thread.title).lineLimit(1)
                  Spacer(minLength: 2)
                  Text(formatAge(thread.updatedAt, now: now)).foregroundStyle(.secondary)
                }.font(.system(size: 11.5))
              }
            }
          }
        }
        Spacer(minLength: 0)
      }
    }
  }
}

func threadSymbol(_ type: String) -> String {
  switch type {
  case "PullRequest": "arrow.triangle.pull"
  case "Issue": "circle.dotted"
  case "CheckSuite": "play"
  case "Commit": "arrow.triangle.branch"
  default: "bell"
  }
}
