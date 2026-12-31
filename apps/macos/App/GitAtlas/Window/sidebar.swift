import SwiftUI

enum SidebarItem: Hashable {
  case repo(String)
  case section(RepoSection)
  case pulls(PullsScope)
  case inbox(InboxTab)
}

struct Sidebar: View {
  @Environment(AppModel.self) private var app
  @State private var resync = 0

  // One repository and one view are highlighted at once, so the list selects a set and a click replaces its own kind.
  private var selection: Binding<Set<SidebarItem>> {
    Binding(
      get: { current },
      set: { picked in
        let added = picked.subtracting(current)
        for item in added {
          switch item {
          case .repo(let path):
            app.selectedPath = path
            app.place = .git
          case .section(let section):
            app.section = section
            app.place = .git
          case .pulls(let scope): app.place = .pulls(scope)
          case .inbox(let tab): app.place = .inbox(tab)
          }
        }
        // A click on a row that was already selected changes nothing in the model, but the list dropped the other highlight.
        if added.isEmpty { resync += 1 }
      })
  }

  private var current: Set<SidebarItem> {
    switch app.place {
    case .pulls(let scope): return [.pulls(scope)]
    case .inbox(let tab): return tab == .participating ? [] : [.inbox(tab)]
    case .git:
      var items = Set<SidebarItem>()
      if let path = app.selectedPath { items.insert(.repo(path)) }
      if app.current != nil { items.insert(.section(app.section)) }
      return items
    }
  }

  var body: some View {
    List(selection: selection) {
      let _ = resync
      Section("Pull requests") {
        ForEach(PullsScope.allCases, id: \.self) { scope in
          Label(scope.rawValue, systemImage: scope.icon).badge(app.github.isSignedIn ? app.github.count(scope) : 0).tag(SidebarItem.pulls(scope))
        }
      }
      Section("Inbox") {
        Label("Unread", systemImage: "tray").badge(app.github.unreadCount).tag(SidebarItem.inbox(.unread))
        Label("All notifications", systemImage: "bell").tag(SidebarItem.inbox(.all))
      }
      Section("Repositories") {
        ForEach(app.repos) { repo in
          Label { MarqueeText(text: repo.name) } icon: { Image(systemName: "folder") }
            .badge(repo.changeCount)
            .tag(SidebarItem.repo(repo.path))
            .contextMenu { Button("Remove from Git Atlas") { app.remove(repo) } }
        }
      }
      if let repo = app.current {
        Section("Git") {
          Label(RepoSection.graph.rawValue, systemImage: "arrow.triangle.branch").tag(SidebarItem.section(.graph))
          Label(RepoSection.changes.rawValue, systemImage: "plusminus.circle").badge(repo.changeCount).tag(SidebarItem.section(.changes))
          Label(RepoSection.compare.rawValue, systemImage: "arrow.left.arrow.right").tag(SidebarItem.section(.compare))
        }
        SidebarRefs(repo: repo)
      }
    }
    .listStyle(.sidebar)
    .safeAreaInset(edge: .bottom, spacing: 0) {
      HStack(spacing: 8) {
        Button { app.chooseRepository() } label: {
          Label("Open Repository…", systemImage: "plus").frame(maxWidth: .infinity, alignment: .leading)
        }
        SettingsLink { Image(systemName: "gearshape") }
          .help("Settings (⌘,)")
          .accessibilityLabel("Settings")
      }
      .buttonStyle(.plain).foregroundStyle(.secondary)
      .padding(.horizontal, 16).padding(.vertical, 12)
      .background(.bar)
    }
  }
}
