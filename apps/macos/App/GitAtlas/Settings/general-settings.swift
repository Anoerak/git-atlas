import GitAtlasKit
import ServiceManagement
import SwiftUI

// How the app looks and whether it starts with the Mac.
struct GeneralPane: View {
  @Environment(AppModel.self) private var app
  @AppStorage(StoreKey.updateChecks, store: AppDefaults.store) private var updateChecks = UpdateChoice.never.rawValue
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue
  @AppStorage(StoreKey.look, store: AppDefaults.store) private var look = Look.standard.rawValue
  @AppStorage(StoreKey.appIcon, store: AppDefaults.store) private var icon = AppIconStyle.standard.rawValue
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
          .disabled(look != Look.standard.rawValue).opacity(look == Look.standard.rawValue ? 1 : 0.45)
      }
      Section {
        LookPicker(selection: $look).frame(maxWidth: .infinity).padding(.vertical, 6)
      } header: {
        Text("Look")
      } footer: {
        Text("A look brings its own light or dark. The notch and the widgets keep their own colours.")
      }
      Section {
        AppIconPicker(selection: $icon).frame(maxWidth: .infinity).padding(.vertical, 6)
          .onChange(of: icon) { AppIcon.apply() }
      } header: {
        Text("App icon")
      } footer: {
        Text("Changes the icon in the Dock and the app switcher while Git Atlas runs.")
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
        Toggle("Author pictures", isOn: $gravatar)
      } header: {
        Text("Startup and pictures")
      } footer: {
        Text("Gravatar looks up each commit author's picture with a hash of their email. For a GitHub noreply address, GitHub is asked with the account number in it. Off, initials are shown.")
      }
      Section {
        Picker("Check for updates", selection: $updateChecks) {
          ForEach(UpdateChoice.allCases) { Text($0.label).tag($0.rawValue) }
        }
        .onChange(of: updateChecks) {
          if updateChecks != UpdateChoice.never.rawValue { Task { await app.hub.updates.check(asked: false) } }
        }
        LabeledContent {
          HStack { UpdateActions(updates: app.hub.updates, offersCheck: true) }
        } label: {
          Text(app.hub.updates.status).fixedSize(horizontal: false, vertical: true)
        }
      } header: {
        Text("Updates")
      } footer: {
        Text("Automatic checks run once a day. GitHub is asked without your account, and nothing is installed for you.")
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
        PickerTile(label: option.label, chosen: option.rawValue == selection) { selection = option.rawValue } sample: {
          AppearanceSample(option: option)
        }
      }
    }
  }
}

private struct LookPicker: View {
  @Binding var selection: String

  var body: some View {
    Grid(horizontalSpacing: 22, verticalSpacing: 14) {
      ForEach(Array(stride(from: 0, to: Look.allCases.count, by: 3)), id: \.self) { start in
        GridRow {
          ForEach(Look.allCases[start..<min(start + 3, Look.allCases.count)]) { look in
            PickerTile(label: look.label, chosen: look.rawValue == selection) { selection = look.rawValue } sample: {
              if let palette = look.palette {
                SamplePage(colours: SampleColours(palette))
              } else {
                AppearanceSample(option: .system)
              }
            }
          }
        }
      }
    }
  }
}

private struct AppIconPicker: View {
  @Binding var selection: String

  var body: some View {
    HStack(alignment: .top, spacing: 8) {
      ForEach(AppIconStyle.allCases) { style in
        let chosen = style.rawValue == selection
        Button { selection = style.rawValue } label: {
          VStack(spacing: 4) {
            Image(nsImage: style.image() ?? AppIcon.shipped).resizable().frame(width: 56, height: 56)
              .padding(3)
              .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(chosen ? AnyShapeStyle(Color.accentColor) : AnyShapeStyle(.clear), lineWidth: 3))
            Text(style.label).font(.caption).foregroundStyle(chosen ? .primary : .secondary)
              .multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
          }
          .frame(width: 70)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(chosen ? .isSelected : [])
      }
    }
  }
}

// A picture to choose by, with its name under it and a ring round the chosen one.
private struct PickerTile<Sample: View>: View {
  let label: String
  let chosen: Bool
  let choose: () -> Void
  @ViewBuilder let sample: Sample

  var body: some View {
    Button(action: choose) {
      VStack(spacing: 7) {
        sample
          .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(chosen ? AnyShapeStyle(Color.accentColor) : AnyShapeStyle(.quaternary), lineWidth: chosen ? 3 : 1))
        Text(label).font(.callout).foregroundStyle(chosen ? .primary : .secondary)
      }
    }
    .buttonStyle(.plain)
    .accessibilityAddTraits(chosen ? .isSelected : [])
  }
}

// The colours of the small picture of the graph.
private struct SampleColours {
  let side, page, line: Color
  let dots: [Color]

  init(side: Color, page: Color, line: Color, dots: [Color]) {
    (self.side, self.page, self.line, self.dots) = (side, page, line, dots)
  }

  init(_ palette: LookPalette) {
    self.init(side: Color(hex: palette.hex(.surface)), page: Color(hex: palette.hex(.background)),
              line: Color(hex: palette.hex(.text), opacity: 0.3), dots: (0..<4).map { Color(hex: palette.hex(.lane($0))) })
  }

  static func system(dark: Bool) -> SampleColours {
    SampleColours(side: Color(hex: dark ? 0x262a31 : 0xe6e8ec), page: dark ? Color(hex: 0x15181d) : .white,
                  line: Color(hex: dark ? 0x565c66 : 0xc4c8d0), dots: [0x0a84ff, 0x30d158, 0xff9f0a, 0xbf5af2].map { Color(hex: $0) })
  }
}

private struct SamplePage: View {
  let colours: SampleColours

  var body: some View {
    HStack(spacing: 0) {
      colours.side.frame(width: 28)
      VStack(alignment: .leading, spacing: 8) {
        ForEach(Array(zip(colours.dots, [46, 34, 52, 28] as [CGFloat]).enumerated()), id: \.offset) { _, row in
          HStack(spacing: 5) {
            Circle().fill(row.0).frame(width: 6, height: 6)
            Capsule().fill(colours.line).frame(width: row.1, height: 4)
          }
        }
      }
      .padding(.leading, 8).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }
    .background(colours.page)
    .frame(width: 104, height: 66)
    .clipShape(.rect(cornerRadius: 10))
    .accessibilityHidden(true)
  }
}

// The system's two appearances; "Match System" is half of each.
private struct AppearanceSample: View {
  let option: Appearance

  var body: some View {
    ZStack {
      SamplePage(colours: .system(dark: option == .dark))
      if option == .system {
        SamplePage(colours: .system(dark: true)).mask { HStack(spacing: 0) { Color.clear; Color.black } }
      }
    }
    .accessibilityHidden(true)
  }
}
