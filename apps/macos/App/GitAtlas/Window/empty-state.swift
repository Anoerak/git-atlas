import SwiftUI

struct EmptyState: View {
  @Environment(AppModel.self) private var app

  var body: some View {
    VStack(spacing: 12) {
      Text("Open a repository").font(.system(size: 15, weight: .semibold))
      Text(app.notice ?? "Choose a folder that is inside a git repository.").foregroundStyle(.secondary)
      Button("Open Repository…") { app.chooseRepository() }.buttonStyle(.glassProminent).controlSize(.large)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
  }
}
