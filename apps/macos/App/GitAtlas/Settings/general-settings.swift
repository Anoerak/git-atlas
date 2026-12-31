import ServiceManagement
import SwiftUI

// How the app looks and whether it starts with the Mac.
struct GeneralPane: View {
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue
  @AppStorage(StoreKey.gravatar, store: AppDefaults.store) private var gravatar = true
  @AppStorage(StoreKey.showMenuBarItem, store: AppDefaults.store) private var showItem = true
  @AppStorage(StoreKey.hideMenuBarItemUntilNeeded, store: AppDefaults.store) private var hideUntilNeeded = false
  @State private var atLogin = SMAppService.mainApp.status == .enabled
  @State private var problem: String?
  @State private var language = AppLanguage.chosen

  var body: some View {
    Form {
      SettingsHeader(pane: .general)
      Section("Appearance") {
        AppearancePicker(selection: $appearance).frame(maxWidth: .infinity).padding(.vertical, 6)
      }
      Section("Language") {
        Picker("Display language", selection: $language) {
          Text("System default").tag(AppLanguage.system)
          Divider()
          ForEach(AppLanguage.choices, id: \.code) { Text(verbatim: $0.name).tag($0.code) }
        }
        .onChange(of: language) { AppLanguage.chosen = language }
        if language != AppLanguage.atLaunch {
          LabeledContent {
            Button("Restart") { AppLanguage.restart() }
          } label: {
            Text("Restart Git Atlas to use the new language.")
          }
        }
      }
      Section("Menu bar") {
        Toggle("Show Git Atlas in the menu bar", isOn: $showItem)
        Toggle("Hide it until something needs me", isOn: $hideUntilNeeded).disabled(!showItem)
      }
      Section {
        Toggle("Open Git Atlas at login", isOn: Binding(get: { atLogin }, set: setLogin))
        if SMAppService.mainApp.status == .requiresApproval {
          Text("Allow Git Atlas under System Settings, General, Login Items.").font(.caption).foregroundStyle(Theme.running)
        }
        if let problem { Text(problem).font(.caption).foregroundStyle(Theme.failing) }
        Toggle("Gravatar pictures", isOn: $gravatar)
      } header: {
        Text("Startup and pictures")
      } footer: {
        Text("Gravatar looks up each commit author's picture with a hash of their email. Off, initials are shown.")
      }
    }
    .formStyle(.grouped)
  }

  private func setLogin(_ on: Bool) {
    do {
      if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
      problem = nil
    } catch {
      problem = String(localized: "The system refused: \(error.localizedDescription)")
    }
    atLogin = SMAppService.mainApp.status == .enabled
  }
}

private struct AppearancePicker: View {
  @Binding var selection: String

  var body: some View {
    HStack(spacing: 22) {
      ForEach(Appearance.allCases) { option in
        let chosen = option.rawValue == selection
        Button { selection = option.rawValue } label: {
          VStack(spacing: 7) {
            AppearanceSample(option: option)
              .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(chosen ? AnyShapeStyle(Color.accentColor) : AnyShapeStyle(.quaternary), lineWidth: chosen ? 3 : 1))
            Text(option.label).font(.callout).foregroundStyle(chosen ? .primary : .secondary)
          }
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(chosen ? .isSelected : [])
      }
    }
  }
}

// A small picture of the graph in one appearance; "Match System" is half of each.
private struct AppearanceSample: View {
  let option: Appearance

  var body: some View {
    ZStack {
      page(dark: option == .dark)
      if option == .system {
        page(dark: true).mask { HStack(spacing: 0) { Color.clear; Color.black } }
      }
    }
    .frame(width: 104, height: 66)
    .clipShape(.rect(cornerRadius: 10))
    .accessibilityHidden(true)
  }

  private func page(dark: Bool) -> some View {
    HStack(spacing: 0) {
      (dark ? Color(hex: 0x262a31) : Color(hex: 0xe6e8ec)).frame(width: 28)
      VStack(alignment: .leading, spacing: 8) {
        ForEach([(0x0a84ff, 46), (0x30d158, 34), (0xff9f0a, 52), (0xbf5af2, 28)], id: \.0) { color, length in
          HStack(spacing: 5) {
            Circle().fill(Color(hex: UInt32(color))).frame(width: 6, height: 6)
            Capsule().fill(dark ? Color(hex: 0x565c66) : Color(hex: 0xc4c8d0)).frame(width: CGFloat(length), height: 4)
          }
        }
      }
      .padding(.leading, 8).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }
    .background(dark ? Color(hex: 0x15181d) : .white)
  }
}
