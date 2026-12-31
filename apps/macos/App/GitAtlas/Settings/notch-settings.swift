import SwiftUI

struct NotchPane: View {
  @AppStorage(StoreKey.notchMode, store: AppDefaults.store) private var mode = NotchDisplayMode.draw.rawValue
  @AppStorage(StoreKey.notchOpenOn, store: AppDefaults.store) private var openOn = NotchOpenMode.hover.rawValue
  @AppStorage(StoreKey.notchHoverDelay, store: AppDefaults.store) private var delay = 300

  var body: some View {
    // The preview takes the place of the pane's card, and stays while the switches scroll under it.
    VStack(spacing: 0) {
      NotchPreview().padding(.horizontal, 20).padding(.top, 16)
      choices
    }
  }

  private var choices: some View {
    Form {
      Section {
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
      } header: {
        Text("The notch")
      } footer: {
        Text("It is on the main display. A hardware notch is extended, never covered.")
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
      SettingsHeader(pane: .notifications)
      Section {
        Toggle("Send notifications", isOn: $notificationsOn)
        QuietToggle()
      } footer: {
        Text("Banners for the same events the notch shows. Which of them also show in the notch is set under Notch, Live Activities.")
      }
    }
    .formStyle(.grouped)
  }
}
