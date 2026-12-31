import SwiftUI

// A short first-run tour: what each part is for, and one button that goes there. It opens once, and again from the Help menu.
struct WelcomeGuide: View {
  @Environment(AppModel.self) private var app
  @Environment(\.dismiss) private var dismiss
  @AppStorage(StoreKey.guideSeen, store: AppDefaults.store) private var seen = false
  @State private var page = 0

  private struct Step {
    let symbol: String
    let title: String
    let text: String
    var action: String?
    var run: (() -> Void)?
  }

  private var steps: [Step] {
    [
      Step(symbol: "point.3.connected.trianglepath.dotted", title: String(localized: "Welcome to Git Atlas"),
           text: String(localized: "Your repositories as a graph, your pull requests and your GitHub inbox, in this window, in the notch and in the menu bar. This takes a minute, and it is in the Help menu if you want it again.")),
      Step(symbol: "folder.badge.plus", title: String(localized: "Open a repository"),
           text: String(localized: "Pick any folder inside a git repository. Git Atlas follows its changes as they happen, so there is nothing to refresh."),
           action: String(localized: "Open Repository…"), run: { app.chooseRepository() }),
      Step(symbol: "arrow.triangle.branch", title: String(localized: "Graph, Changes, Compare"),
           text: String(localized: "Click a commit to see its files, and a file to read its diff in the panel below. Right-click anything for its menu, and rest the pointer on a commit or a branch for its card. Fetch, Pull and Push are in the toolbar."),
           action: String(localized: "Show the Graph"), run: { go { app.place = .git; app.section = .graph } }),
      Step(symbol: "arrow.triangle.pull", title: String(localized: "Pull requests and Inbox"),
           text: String(localized: "Sign in with a token (classic, scopes repo and read:org). You get the pull requests that need you, their checks and conversation as GitHub shows it, and your notifications. The token stays in your Keychain."),
           action: String(localized: "Open Pull Requests"), run: { go { app.place = .pulls(.needsYou) } }),
      Step(symbol: "rectangle.topthird.inset.filled", title: String(localized: "The notch"),
           text: String(localized: "Rest the pointer on the notch, drawn at the top of the main display if there is none, to open Graph, Changes, Pull requests and Inbox. A rebase stopped on a conflict, a push, checks and review requests show there as they happen. The notch and the menu bar icon can each be switched off in Settings."),
           action: String(localized: "Open Settings"), run: { Task { try? await Task.sleep(for: .milliseconds(300)); openSettingsWindow() }; dismiss() }),
      Step(symbol: "keyboard", title: String(localized: "Keyboard"),
           text: String(localized: "⌘1 Needs you, ⌘2 Unread, ⌘3 Graph, ⌘4 Changes, ⌘5 Compare, ⌘R refresh. ⌥⌘F Fetch, ⌥⌘L Pull, ⌥⌘P Push. Arrow keys move through lists and file trees, Return opens, Left and Right fold a folder.")),
    ]
  }

  // Leaves the guide, then goes: the window behind it changes as the sheet closes.
  private func go(_ change: @escaping () -> Void) {
    dismiss()
    change()
  }

  var body: some View {
    let steps = steps
    let step = steps[page]
    VStack(spacing: 0) {
      HStack {
        Spacer()
        Button("Skip") { dismiss() }.buttonStyle(.plain).foregroundStyle(.secondary).keyboardShortcut(.cancelAction)
      }
      Spacer(minLength: 0)
      VStack(spacing: 14) {
        Image(systemName: step.symbol).font(.system(size: 34, weight: .regular)).foregroundStyle(Color.accentColor)
          .frame(width: 76, height: 76).glassEffect(.regular, in: Circle())
        Text(step.title).font(.title2.weight(.semibold))
        Text(step.text).font(.body).foregroundStyle(.secondary).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
        if let action = step.action, let run = step.run {
          Button(action) { run() }.buttonStyle(.glass).controlSize(.large)
        }
      }
      .frame(maxWidth: 400)
      .id(page)
      Spacer(minLength: 0)
      HStack {
        Button("Back") { page -= 1 }.buttonStyle(.glass).opacity(page == 0 ? 0 : 1).disabled(page == 0)
        Spacer()
        HStack(spacing: 6) {
          ForEach(steps.indices, id: \.self) { Circle().fill($0 == page ? Color.accentColor : Color.secondary.opacity(0.3)).frame(width: 7, height: 7) }
        }
        .accessibilityElement(children: .ignore).accessibilityLabel("Step \(page + 1) of \(steps.count)")
        Spacer()
        if page < steps.count - 1 {
          Button("Next") { withAnimation { page += 1 } }.buttonStyle(.glassProminent).keyboardShortcut(.defaultAction)
        } else {
          Button("Get started") { dismiss() }.buttonStyle(.glassProminent).keyboardShortcut(.defaultAction)
        }
      }
    }
    .padding(20)
    .frame(width: 520, height: 420)
    .onDisappear { seen = true }
    #if DEBUG
    // GITATLAS_GUIDE=<page> opens the guide on that page.
    .onAppear { if let start = ProcessInfo.processInfo.environment["GITATLAS_GUIDE"].flatMap(Int.init) { page = min(start, steps.count - 1) } }
    #endif
  }
}
