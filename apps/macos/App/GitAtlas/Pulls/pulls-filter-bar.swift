import GitAtlasKit
import SwiftUI

// The table's filters, as glass menus. Within one filter any value matches; across filters all of them must.
struct PullsFilterBar: View {
  @Bindable var github: GitHubModel

  var body: some View {
    let pulls = github.allPulls()
    GlassEffectContainer(spacing: 8) {
      HStack(spacing: 8) {
        FilterMenu(title: "Repository", values: Array(Set(pulls.map(\.repo))).sorted(), selection: $github.prView.repos, name: { $0.split(separator: "/").last.map(String.init) ?? $0 })
        FilterMenu(title: "Author", values: Array(Set(pulls.map(\.author))).sorted(), selection: $github.prView.authors, name: { $0 })
        FilterMenu(title: "State", values: PrState.allCases.map(\.rawValue), selection: $github.prView.states, name: { PrState(rawValue: $0)?.text ?? $0 })
        FilterMenu(title: "Checks", values: ChecksState.allCases.map(\.rawValue), selection: checksBinding, name: { ChecksState(rawValue: $0).map(checksText) ?? $0 })
        Toggle("Needs attention", isOn: $github.prView.attentionOnly).toggleStyle(.button).buttonStyle(.glass)
        Spacer()
      }
      .padding(.horizontal, 12).padding(.vertical, 8)
    }
  }

  private var checksBinding: Binding<[String]> {
    Binding(get: { github.prView.checks.map(\.rawValue) }, set: { github.prView.checks = $0.compactMap(ChecksState.init(rawValue:)) })
  }
}
