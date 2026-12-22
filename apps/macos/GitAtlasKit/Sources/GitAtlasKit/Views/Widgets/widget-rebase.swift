import SwiftUI
import WidgetKit

public struct RebaseSmallView: View {
  var repo: WidgetRepo?
  public init(repo: WidgetRepo?) { self.repo = repo }

  public var body: some View {
    if let repo, let operation = repo.operation {
      VStack(alignment: .leading, spacing: 5) {
        WidgetHeader(symbol: "arrow.triangle.merge", title: "\(operationName(operation)) stopped", tint: repo.conflicts.isEmpty ? WidgetInk.running : WidgetInk.failing)
        Text(repo.branch ?? repo.name).font(.system(size: 15, weight: .bold)).lineLimit(2).minimumScaleFactor(0.8)
        if let step = repo.step, let total = repo.total { Text("step \(step) of \(total)").font(.system(size: 11.5)).foregroundStyle(.secondary) }
        if !repo.conflicts.isEmpty {
          HStack(spacing: 5) {
            Text("U").font(.system(size: 9, weight: .bold)).foregroundStyle(WidgetInk.failing).frame(width: 14, height: 14).background(.quaternary, in: RoundedRectangle(cornerRadius: 3))
            Text("\(repo.conflicts.count) file\(repo.conflicts.count == 1 ? "" : "s") in conflict").font(.system(size: 11.5))
          }
        }
        Spacer(minLength: 0)
        WidgetLink(URL(string: "gitatlas://editor?path=\(repo.path.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? "")")!) {
          Label("Open in VS Code", systemImage: "arrow.up.forward.square").font(.system(size: 11, weight: .medium)).foregroundStyle(WidgetInk.accent)
        }
      }
    } else {
      WidgetEmpty(symbol: "checkmark.seal", title: "Nothing in progress", detail: "A stopped rebase, merge, cherry-pick or revert shows up here.")
    }
  }
}

func operationName(_ kind: OperationKind) -> String {
  switch kind {
  case .rebase: "Rebase"
  case .merge: "Merge"
  case .cherryPick: "Cherry-pick"
  case .revert: "Revert"
  }
}
