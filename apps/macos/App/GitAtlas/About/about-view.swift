import AppKit
import GitAtlasKit
import SwiftUI
import UniformTypeIdentifiers

// The facts of this build and this system, the very text a bug report holds.
enum AppFacts {
  static var current: SystemFacts {
    #if DEBUG
    let configuration = "debug"
    #else
    let configuration = "release"
    #endif
    return SystemFacts.read(info: Bundle.main.infoDictionary ?? [:], configuration: configuration)
  }
}

struct AboutView: View {
  private let facts = AppFacts.current
  private static let home = "https://github.com/\(BugReport.repository)"

  var body: some View {
    VStack(spacing: 12) {
      Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 96, height: 96).accessibilityHidden(true)
      Text("Git Atlas").font(.title.bold())
      Text(facts.build.isEmpty ? facts.version : "\(facts.version) (build \(facts.build))").foregroundStyle(.secondary)
      Text(facts.lines).font(.system(size: 11, design: .monospaced)).textSelection(.enabled)
        .frame(maxWidth: .infinity, alignment: .leading).padding(10)
        .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
      HStack {
        Button("Copy") { copyText(facts.lines) }
        Button("Save…") { save() }
      }
      HStack(spacing: 16) {
        Link("GitHub", destination: URL(string: Self.home)!)
        Link("Releases", destination: URL(string: "\(Self.home)/releases")!)
      }
      Text("MIT License, © 2026 Anørak").font(.caption).foregroundStyle(.secondary)
    }
    .padding(24)
    .frame(width: 460)
  }

  private func save() {
    let panel = NSSavePanel()
    panel.nameFieldStringValue = "git-atlas-about.txt"
    panel.allowedContentTypes = [.plainText]
    guard panel.runModal() == .OK, let url = panel.url else { return }
    do {
      try Data((facts.lines + "\n").utf8).write(to: url)
    } catch {
      NSAlert(error: error).runModal()
    }
  }
}

// The menu entries that open the two windows.
struct OpenWindowButton: View {
  let title: String
  let id: String
  @Environment(\.openWindow) private var openWindow

  var body: some View {
    Button(title) {
      openWindow(id: id)
      NSApp.activate()
    }
  }
}
