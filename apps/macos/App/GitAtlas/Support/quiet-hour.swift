import GitAtlasKit
import SwiftUI
import WidgetKit

// "Quiet for 1 hour", the same state the control in Control Center sets: kept as the moment it ends.
struct QuietToggle: View {
  @State private var until = QuietState.read().until

  private var quiet: Bool { QuietState(until: until).isQuiet(at: Date()) }

  var body: some View {
    Toggle(title, isOn: Binding(get: { quiet }, set: set))
      .onAppear { until = QuietState.read().until }
  }

  private var title: String {
    guard quiet, let until else { return String(localized: "Quiet for 1 hour") }
    return String(localized: "Quiet until \(until.formatted(date: .omitted, time: .shortened))")
  }

  private func set(_ on: Bool) {
    let state = QuietState(until: on ? Date().addingTimeInterval(3600) : nil)
    state.write()
    until = state.until
    ControlCenter.shared.reloadControls(ofKind: "dev.gitatlas.control.quiet")
  }
}
