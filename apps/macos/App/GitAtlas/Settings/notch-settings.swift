import SwiftUI

struct NotchPane: View {
  @AppStorage(StoreKey.notchMode, store: AppDefaults.store) private var mode = NotchDisplayMode.draw.rawValue
  @AppStorage(StoreKey.notchOpenOn, store: AppDefaults.store) private var openOn = NotchOpenMode.hover.rawValue
  @AppStorage(StoreKey.notchHoverDelay, store: AppDefaults.store) private var delay = 300

  var body: some View {
    Form {
      Section("The notch") {
        LabeledContent("Display") {
          VStack(alignment: .trailing, spacing: 1) {
            Text("Main display").foregroundStyle(.secondary)
            Text("A hardware notch is extended, never covered").font(.caption).foregroundStyle(.secondary)
          }
        }
        Picker("If the main display has no notch", selection: $mode) {
          ForEach(NotchDisplayMode.allCases) { Text($0.rawValue).tag($0.rawValue) }
        }
        .pickerStyle(.segmented)
        Picker("Open", selection: $openOn) {
          ForEach(NotchOpenMode.allCases) { Text($0.rawValue).tag($0.rawValue) }
        }
        .pickerStyle(.segmented)
        LabeledContent {
          HStack {
            Slider(value: Binding(get: { Double(delay) }, set: { delay = Int($0) }), in: 100...1000, step: 50).frame(width: 160)
            Text("\(delay) ms").monospacedDigit().foregroundStyle(.secondary).frame(width: 60, alignment: .trailing)
          }
        } label: {
          VStack(alignment: .leading, spacing: 1) {
            Text("Hover delay")
            Text("Time the pointer rests on the notch").font(.caption).foregroundStyle(.secondary)
          }
        }
        .disabled(openOn != NotchOpenMode.hover.rawValue)
      }
      ActivitiesSection()
    }
    .formStyle(.grouped)
  }
}

struct NotificationsPane: View {
  @AppStorage(StoreKey.notificationsOn, store: AppDefaults.store) private var notificationsOn = true

  var body: some View {
    Form {
      Section("Notifications") {
        Toggle("Send notifications", isOn: $notificationsOn)
        QuietToggle()
        Text("Banners for the same events the notch shows. Which of them also show in the notch is set under Notch, Live Activities.").font(.caption).foregroundStyle(.secondary)
      }
    }
    .formStyle(.grouped)
  }
}
