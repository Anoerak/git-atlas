import SwiftUI

struct EmptyState: View {
  @Environment(AppModel.self) private var app

  var body: some View {
    VStack(spacing: 12) {
      Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 96, height: 96).accessibilityHidden(true)
      Text("Open a repository").font(.system(size: 20, weight: .semibold))
      Text(app.notice ?? String(localized: "Choose a folder that is inside a git repository.")).foregroundStyle(.secondary)
      Button("Open Repository…") { app.chooseRepository() }.buttonStyle(.glassProminent).controlSize(.large)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
  }
}
