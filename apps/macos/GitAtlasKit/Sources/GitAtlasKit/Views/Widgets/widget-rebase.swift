import SwiftUI
import WidgetKit

public struct RebaseSmallView: View {
  var repo: WidgetRepo?
  public init(repo: WidgetRepo?) { self.repo = repo }

  public var body: some View {
    if let repo, let operation = repo.operation {
      VStack(alignment: .leading, spacing: 5) {
        WidgetHeader(symbol: "arrow.triangle.merge", title: "\(operationName(operation)) \(String(localized: "operation.stopped", defaultValue: "stopped", bundle: .module))", tint: repo.conflicts.isEmpty ? WidgetInk.running : WidgetInk.failing)
        Text(repo.branch ?? repo.name).font(.system(size: 15, weight: .bold)).lineLimit(2).minimumScaleFactor(0.8)
        if let step = repo.step, let total = repo.total { Text("step \(step) of \(total)", bundle: .module).font(.system(size: 11.5)).foregroundStyle(.secondary) }
        if !repo.conflicts.isEmpty {
          HStack(spacing: 5) {
            Text("U").font(.system(size: 9, weight: .bold)).foregroundStyle(WidgetInk.failing).frame(width: 14, height: 14).background(.quaternary, in: RoundedRectangle(cornerRadius: 3))
            Text("\(repo.conflicts.count) files in conflict", bundle: .module).font(.system(size: 11.5))
          }
        }
        Spacer(minLength: 0)
        WidgetLink(URL(string: "gitatlas://editor?path=\(repo.path.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? "")")!) {
          Label(String(localized: "Open in VS Code", bundle: .module), systemImage: "arrow.up.forward.square").font(.system(size: 11, weight: .medium)).foregroundStyle(WidgetInk.accent)
        }
      }
    } else {
      WidgetEmpty(symbol: "checkmark.seal", title: String(localized: "Nothing in progress", bundle: .module), detail: String(localized: "A stopped rebase, merge, cherry-pick or revert shows up here.", bundle: .module))
    }
  }
}

func operationName(_ kind: OperationKind) -> String {
  switch kind {
  case .rebase: String(localized: "Rebase", bundle: .module)
  case .merge: String(localized: "Merge", bundle: .module)
  case .cherryPick: String(localized: "Cherry-pick", bundle: .module)
  case .revert: String(localized: "Revert", bundle: .module)
  }
}
