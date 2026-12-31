import GitAtlasKit
import SwiftUI

// The row at the height of the notch: the repository on the left, actions on the right, and the camera in between left empty.
struct NotchHeader: View {
  let model: NotchModel
  let controller: NotchController
  // In the menu bar popover there is no camera to leave room for.
  var inMenuBar = false
  @Environment(AppModel.self) private var app

  var body: some View {
    HStack(spacing: 0) {
      repository.frame(maxWidth: .infinity, alignment: .leading)
      if !inMenuBar { Color.clear.frame(width: model.geometry.headerGap) }
      actions.frame(maxWidth: inMenuBar ? nil : .infinity, alignment: .trailing)
    }
    .frame(height: inMenuBar ? 36 : model.geometry.height)
  }

  // The chip is the repository picker, with its branch.
  private var repository: some View {
    Menu {
      ForEach(app.hub.repos) { repo in
        Button { app.hub.select(repo.path) } label: { Label(repo.name, systemImage: repo.path == app.selectedPath ? "checkmark" : "folder") }
      }
      Divider()
      Button("Open Repository…") { app.chooseRepository() }
    } label: {
      Label { MarqueeText(text: chipTitle, truncation: .middle) } icon: { Image(systemName: "arrow.triangle.branch") }
    }
    .menuStyle(.button).buttonStyle(.glassProminent).tint(Theme.accent).controlSize(.small)
    .help(chipTitle)
    .frame(maxWidth: chipLimit, alignment: .leading)
    .padding(.leading, Self.chipPadding)
  }

  private static let chipPadding: CGFloat = 12

  // What is left of the panel's content on one side of the camera's gap: a long branch name is cut in the middle, never pushed over the camera or the icons.
  private var chipLimit: CGFloat? {
    if inMenuBar { return 260 }
    let panel = model.expanded ? NotchController.expandedSize.width : NotchController.openSize.width
    return (panel - 2 * NotchShape.openEar - model.geometry.headerGap) / 2 - Self.chipPadding
  }

  private var chipTitle: String {
    guard let repo = app.current else { return String(localized: "No repository") }
    return repo.status?.branch.map { "\(repo.name)  \($0)" } ?? repo.name
  }

  private var actions: some View {
    GlassEffectContainer(spacing: 6) {
      HStack(spacing: 6) {
        if model.tab == .graph {
          icon(model.expanded ? "arrow.down.right.and.arrow.up.left" : "arrow.up.left.and.arrow.down.right", help: model.expanded ? String(localized: "Fold the graph back") : String(localized: "Extend the graph")) { controller.toggleExpanded() }
        }
        icon("macwindow", help: String(localized: "Open Git Atlas")) { controller.close(); app.showWindow() }
        NotchOptionsMenu(controller: controller)
      }
    }
    .padding(.trailing, 12)
  }

  private func icon(_ symbol: String, help: String, action: @escaping () -> Void) -> some View {
    Button(action: action) { Image(systemName: symbol).font(.system(size: 11, weight: .semibold)).frame(width: 14, height: 12) }
      .buttonStyle(.glass).controlSize(.small).help(help).accessibilityLabel(help)
  }
}
