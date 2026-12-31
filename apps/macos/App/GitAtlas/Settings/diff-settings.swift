import SwiftUI

// How a diff looks: the layout it opens in and the colours of its added and removed lines, one pair for each appearance.
struct DiffSettingsSection: View {
  @AppStorage(StoreKey.diffMode, store: AppDefaults.store) private var layout = DiffMode.inline.rawValue
  @AppStorage(StoreKey.diffAddedLight, store: AppDefaults.store) private var addedLight = DiffColors.addedLight
  @AppStorage(StoreKey.diffRemovedLight, store: AppDefaults.store) private var removedLight = DiffColors.removedLight
  @AppStorage(StoreKey.diffAddedDark, store: AppDefaults.store) private var addedDark = DiffColors.addedDark
  @AppStorage(StoreKey.diffRemovedDark, store: AppDefaults.store) private var removedDark = DiffColors.removedDark

  var body: some View {
    Section {
      Picker("Layout", selection: $layout) {
        ForEach(DiffMode.allCases, id: \.rawValue) { Label($0.title, systemImage: $0.symbol).tag($0.rawValue) }
      }
      .pickerStyle(.segmented)
      LabeledContent("Added lines") { pickers(light: $addedLight, dark: $addedDark) }
      LabeledContent("Removed lines") { pickers(light: $removedLight, dark: $removedDark) }
      HStack(spacing: 10) {
        DiffSample(colors: DiffColors(added: addedLight, removed: removedLight, dark: false), dark: false)
        DiffSample(colors: DiffColors(added: addedDark, removed: removedDark, dark: true), dark: true)
      }
      HStack {
        Spacer()
        Button("Reset the colours", action: reset).disabled(isStandard)
      }
    } header: {
      Text("Diff")
    } footer: {
      Text("The layout is what a diff opens in. The button in a diff's header changes that one view only.")
    }
  }

  private func pickers(light: Binding<Int>, dark: Binding<Int>) -> some View {
    HStack(spacing: 14) {
      ColorPicker("Light", selection: color(light), supportsOpacity: false)
      ColorPicker("Dark", selection: color(dark), supportsOpacity: false)
    }
  }

  private func color(_ value: Binding<Int>) -> Binding<Color> {
    Binding(get: { Color(hex: UInt32(value.wrappedValue)) }, set: { value.wrappedValue = $0.hexValue })
  }

  private var isStandard: Bool {
    (addedLight, removedLight, addedDark, removedDark) == (DiffColors.addedLight, DiffColors.removedLight, DiffColors.addedDark, DiffColors.removedDark)
  }

  private func reset() {
    (addedLight, removedLight, addedDark, removedDark) = (DiffColors.addedLight, DiffColors.removedLight, DiffColors.addedDark, DiffColors.removedDark)
  }
}

// Three lines on the page of one appearance, in the colours that appearance has been given.
private struct DiffSample: View {
  let colors: DiffColors
  let dark: Bool

  var body: some View {
    VStack(spacing: 0) {
      row("12", "13", " ", "let limit = 20", .clear, .clear, nil)
      row("13", "", "−", "let limit = 10", colors.removedLine, colors.removedNumber, colors.removed)
      row("", "14", "+", "let limit = 25", colors.addedLine, colors.addedNumber, colors.added)
    }
    .font(.system(size: 10.5, design: .monospaced))
    .background(dark ? Color(hex: 0x0d1117) : .white)
    .foregroundStyle(dark ? Color(hex: 0xe6edf3) : Color(hex: 0x1f2328))
    .clipShape(RoundedRectangle(cornerRadius: 6))
    .overlay(RoundedRectangle(cornerRadius: 6).stroke(.quaternary))
    .environment(\.colorScheme, dark ? .dark : .light)
  }

  private func row(_ old: String, _ new: String, _ sign: String, _ text: String, _ line: Color, _ number: Color, _ tint: Color?) -> some View {
    HStack(spacing: 0) {
      Text(old).frame(width: 24, alignment: .trailing).padding(.horizontal, 3).frame(maxHeight: .infinity).background(number)
      Text(new).frame(width: 24, alignment: .trailing).padding(.horizontal, 3).frame(maxHeight: .infinity).background(number)
      Text(sign).frame(width: 14).foregroundStyle(tint ?? .secondary)
      Text(text).frame(maxWidth: .infinity, alignment: .leading)
    }
    .frame(height: 18).background(line)
  }
}
