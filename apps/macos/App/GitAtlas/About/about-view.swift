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

// Laid out as About This Mac is: the icon, the name, the facts in two columns, on the window's glass.
struct AboutView: View {
  private let facts = AppFacts.current
  private static let home = "https://github.com/\(BugReport.repository)"
  @State private var copied = false
  @Environment(\.openWindow) private var openWindow
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue

  var body: some View {
    VStack(spacing: 0) {
      Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 112, height: 112).accessibilityHidden(true)
      Text("Git Atlas").font(.system(size: 28, weight: .bold)).padding(.top, 10)
      Text(facts.build.isEmpty ? "Version \(facts.version)" : "Version \(facts.version) (\(facts.build))")
        .font(.system(size: 12)).foregroundStyle(.secondary).textSelection(.enabled).padding(.top, 2)
      Grid(alignment: .leadingFirstTextBaseline, horizontalSpacing: 10, verticalSpacing: 6) {
        ForEach(facts.rows, id: \.label) { row in
          GridRow {
            Text(shown(row).label).fontWeight(.semibold).gridColumnAlignment(.trailing)
            Text(shown(row).value).foregroundStyle(.secondary).textSelection(.enabled).lineLimit(1).fixedSize()
          }
        }
      }
      .font(.system(size: 12))
      .padding(.top, 18)
      HStack(spacing: 8) {
        Button(copied ? "Copied" : "Copy Info") {
          copyText(facts.lines)
          copied = true
          Task {
            try? await Task.sleep(for: .seconds(1.5))
            copied = false
          }
        }
        Button("Save…") { save() }
      }
      .buttonStyle(.glass)
      .padding(.top, 20)
      HStack(spacing: 14) {
        Link("GitHub", destination: URL(string: Self.home)!)
        Link("Releases", destination: URL(string: "\(Self.home)/releases")!)
        Button("Report a Bug…") { openWindow(id: "report") }.buttonStyle(.link)
      }
      .font(.system(size: 11))
      .padding(.top, 20)
      Text("MIT License · © 2026 Anørak").font(.system(size: 10)).foregroundStyle(.tertiary).padding(.top, 8)
    }
    .padding(.horizontal, 24)
    .padding(.bottom, 20)
    .frame(width: 300)
    .containerBackground(.thickMaterial, for: .window)
    .preferredColorScheme((Appearance(rawValue: appearance) ?? .system).scheme)
  }

  // On screen the facts follow the app's language; the copied text and the bug report stay English for whoever reads them.
  private func shown(_ row: SystemFacts.Row) -> (label: String, value: String) {
    switch row.label {
    case "Built with": return (String(localized: "Built with"), row.value)
    case "Build": return (String(localized: "about.build", defaultValue: "Build"), row.value)
    case "System": return (String(localized: "System"), row.value)
    case "Language":
      let running = Bundle.main.preferredLocalizations.first
      return (String(localized: "Language"), AppLanguage.choices.first { $0.code == running }?.name ?? row.value)
    default: return (row.label, row.value)
    }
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
