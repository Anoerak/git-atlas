import SwiftUI
import WidgetKit

// Rows shared by the Pull requests widget and the large graph widget.
struct WidgetPullRow: View {
  var pull: WidgetPull
  var now: Date
  var size: CGFloat = 11.5

  var body: some View {
    HStack(spacing: 5) {
      Image(systemName: pull.section == "review" ? "clock" : "arrow.triangle.pull").foregroundStyle(pull.section == "review" ? WidgetInk.running : .secondary).frame(width: 13)
      Text(verbatim: "#\(pull.number)").foregroundStyle(.secondary).monospacedDigit()
      Text(pull.title).lineLimit(1)
      Spacer(minLength: 2)
      InitialsDot(pull.author, size: 15)
      ChecksGlyph(pull.checks)
      Text(formatAge(pull.updatedAt, now: now)).foregroundStyle(.secondary).frame(width: 24, alignment: .trailing)
    }.font(.system(size: size))
  }
}

public struct PullsMediumView: View {
  var snapshot: WidgetSnapshot
  var now: Date
  public init(snapshot: WidgetSnapshot, now: Date) { self.snapshot = snapshot; self.now = now }

  public var body: some View {
    if !snapshot.signedIn {
      WidgetEmpty(symbol: "person.crop.circle.badge.questionmark", title: String(localized: "Not signed in", bundle: .module), detail: String(localized: "Open Git Atlas to sign in to GitHub.", bundle: .module))
    } else {
      VStack(alignment: .leading, spacing: 5) {
        WidgetHeader(symbol: "arrow.triangle.pull", title: String(localized: "Pull requests", bundle: .module), trailing: updatedShort(snapshot, now: now))
        summary
        if snapshot.pulls.isEmpty {
          Text("No open pull requests.", bundle: .module).font(.system(size: 12)).foregroundStyle(.secondary).padding(.top, 4)
        } else {
          VStack(alignment: .leading, spacing: 5) {
            ForEach(snapshot.pulls.prefix(4)) { pull in
              WidgetLink(URL(string: "gitatlas://pull?url=\(pull.url.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? "")")!) {
                WidgetPullRow(pull: pull, now: now)
              }
            }
          }
        }
        Spacer(minLength: 0)
      }
    }
  }

  private var summary: some View {
    HStack(spacing: 5) {
      Text("\(snapshot.needs.total) need you", bundle: .module).fontWeight(.semibold)
      if snapshot.needs.failing > 0 {
        Text("·").foregroundStyle(.secondary)
        Text("\(snapshot.needs.failing) of yours are failing", bundle: .module).foregroundStyle(WidgetInk.failing)
      }
    }.font(.system(size: 11.5)).lineLimit(1)
  }
}
