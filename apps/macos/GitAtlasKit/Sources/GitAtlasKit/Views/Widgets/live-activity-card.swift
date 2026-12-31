import SwiftUI

// The system Live Activity's card. The extension shows it, and Settings previews it.
public func liveTintColor(_ name: String) -> Color {
  switch name {
  case "alert": .red
  case "running": .orange
  case "ok": .green
  default: .blue
  }
}

public struct LiveActivityLines: View {
  let state: LiveActivityState
  public init(state: LiveActivityState) { self.state = state }

  public var body: some View {
    VStack(alignment: .leading, spacing: 2) {
      Text(state.title).font(.system(size: 13, weight: .semibold)).lineLimit(1)
      Text(state.subtitle).font(.system(size: 11)).foregroundStyle(.secondary).lineLimit(1)
    }
  }
}

public struct LiveActivityCard: View {
  let state: LiveActivityState
  public init(state: LiveActivityState) { self.state = state }

  public var body: some View {
    HStack(spacing: 10) {
      Image(systemName: state.symbol).font(.system(size: 18)).foregroundStyle(liveTintColor(state.tint)).frame(width: 24)
      LiveActivityLines(state: state)
      Spacer(minLength: 4)
      if let count = state.count { Text(count).font(.system(size: 17, weight: .bold)).monospacedDigit() }
    }.padding(12)
  }
}
