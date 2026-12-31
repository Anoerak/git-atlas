import GitAtlasKit
import SwiftUI

// The open notch: the camera row, the status line, the four tabs, the tab's content and a footer. Laid out for its full size.
struct NotchOpenView: View {
  let model: NotchModel
  let controller: NotchController
  var inMenuBar = false
  @Environment(AppModel.self) private var app

  var body: some View {
    VStack(spacing: 0) {
      NotchHeader(model: model, controller: controller, inMenuBar: inMenuBar)
      NotchStatusLine(model: model)
      NotchActivityStrip(controller: controller)
      NotchTabs(model: model).padding(.top, 2).padding(.bottom, 6)
      tab.frame(maxWidth: .infinity, maxHeight: .infinity)
      NotchFooter(model: model)
    }
    .padding(.horizontal, 9)
    .font(Theme.base).foregroundStyle(Theme.text)
    .environment(\.colorScheme, .dark)
    // The panel is never the active window, and glass would draw its inactive, dimmed look.
    .environment(\.controlActiveState, .key)
  }

  @ViewBuilder private var tab: some View {
    switch model.tab {
    case .graph: NotchRepoGate { NotchGraphTab(repo: $0, model: model, controller: controller) }
    case .changes: NotchRepoGate { NotchChangesTab(repo: $0, controller: controller) }
    case .pulls: NotchGitHubGate { NotchPullsTab(controller: controller) }
    case .inbox: NotchGitHubGate { NotchInboxTab() }
    }
  }
}

// What a tab shows when there is nothing to show yet.
struct NotchRepoGate<Content: View>: View {
  @Environment(AppModel.self) private var app
  @ViewBuilder let content: (RepoModel) -> Content

  var body: some View {
    if let repo = app.current { content(repo) } else { NotchEmpty(text: String(localized: "Open a repository in the window to see it here."), action: String(localized: "Open Git Atlas")) { app.showWindow() } }
  }
}

struct NotchGitHubGate<Content: View>: View {
  @Environment(AppModel.self) private var app
  @ViewBuilder let content: () -> Content

  var body: some View {
    if app.github.isSignedIn { content() } else { NotchEmpty(text: String(localized: "Sign in to GitHub in the window to see your pull requests and inbox."), action: String(localized: "Open Git Atlas")) { app.showWindow() } }
  }
}

struct NotchEmpty: View {
  let text: String
  let action: String
  let perform: () -> Void

  var body: some View {
    VStack(spacing: 10) {
      Text(text).foregroundStyle(Theme.secondary).multilineTextAlignment(.center)
      Button(action, action: perform).buttonStyle(.glass)
    }
    .padding(20)
  }
}
