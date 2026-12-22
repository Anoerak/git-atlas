import GitAtlasKit
import SwiftUI

// The open form of an activity: what it is, how far it has come, and what can be done about it. Laid out for its full size.
struct NotchActivityCard: View {
  let activity: Activity
  let model: NotchModel
  let controller: NotchController
  @Environment(AppModel.self) private var app

  static let width: CGFloat = 620

  static func height(for activity: Activity) -> CGFloat {
    switch activity.body {
    case .operation(let op): 140 + 26 * CGFloat(min(op.files.count, 5))
    case .checks(let checks): 130 + 26 * CGFloat(max(1, min(checks.checks.count, 7)))
    case .push: 160
    case .pull: 130
    }
  }

  var body: some View {
    VStack(spacing: 0) {
      header
      content.padding(.horizontal, 10).frame(maxWidth: .infinity, alignment: .leading)
      Spacer(minLength: 0)
    }
    .padding(.horizontal, 9)
    .font(Theme.base).foregroundStyle(Theme.text)
    .environment(\.colorScheme, .dark)
    .environment(\.controlActiveState, .key)
  }

  // The camera sits between the title and the numbers.
  private var header: some View {
    HStack(spacing: 0) {
      HStack(spacing: 7) {
        Button { controller.hideCard() } label: { Image(systemName: "chevron.left").font(.system(size: 11, weight: .semibold)) }.accessibilityLabel("Back to the activities")
          .buttonStyle(.plain).foregroundStyle(Theme.secondary).help("Back to the tabs")
        Image(systemName: activity.symbol).foregroundStyle(tintColor(activity.tint))
        Text(activity.title).fontWeight(.bold).foregroundStyle(Theme.strong).lineLimit(1)
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      Color.clear.frame(width: model.geometry.headerGap)
      Text(meta).foregroundStyle(Theme.secondary).lineLimit(1).frame(maxWidth: .infinity, alignment: .trailing)
    }
    .padding(.horizontal, 10)
    .frame(height: model.geometry.height)
  }

  private var meta: String {
    switch activity.body {
    case .operation(let op): op.step.flatMap { step in op.total.map { "Step \(step) of \($0)" } } ?? activity.repoName
    case .push: repoModel?.status.map { $0.ahead > 0 ? "\($0.ahead) \($0.ahead == 1 ? "commit" : "commits")" : activity.repoName } ?? activity.repoName
    case .checks(let checks): "#\(checks.number) · \(activity.repoName)"
    case .pull(let pull): "#\(pull.number) · \(activity.repoName)"
    }
  }

  @ViewBuilder private var content: some View {
    switch activity.body {
    case .operation(let op): OperationCardBody(activity: activity, op: op, repo: repoModel, controller: controller)
    case .checks(let checks): ChecksCardBody(checks: checks, controller: controller)
    case .push(let push): PushCardBody(activity: activity, push: push, repo: repoModel, controller: controller)
    case .pull(let pull): PullCardBody(activity: activity, pull: pull, controller: controller)
    }
  }

  private var repoModel: RepoModel? { app.repos.first { $0.path == activity.repoPath } }
}
