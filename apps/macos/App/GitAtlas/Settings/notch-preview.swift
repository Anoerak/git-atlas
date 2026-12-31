import AppKit
import GitAtlasKit
import SwiftUI

// What the switches of the Notch pane add up to, going through made-up activities: the notch drawn by the views that draw the real
// one, and the system's Live Activity when the menu bar is asked for. It stays above the switches, so a change shows at once.
struct NotchPreview: View {
  @AppStorage(StoreKey.notchMode, store: AppDefaults.store) private var mode = NotchDisplayMode.draw.rawValue
  @AppStorage(StoreKey.activitiesIn, store: AppDefaults.store) private var placement = ActivityPlacement.notch.rawValue
  @AppStorage(StoreKey.notchLine, store: AppDefaults.store) private var line = true
  @AppStorage(StoreKey.showMenuBarItem, store: AppDefaults.store) private var menuBarItem = true
  // The switches of the kinds write by key, so they are read again whenever the defaults change.
  @State private var kinds = ActivityKind.allCases.filter { AppDefaults.shows($0) }
  @State private var step = 0

  // How many things the made-up account has waiting.
  private static let needs = 3
  private static let barHeight: CGFloat = 32

  private var samples: [Activity] { ActivitySamples.list { kinds.contains($0) } }
  private var hardware: Bool { (NSScreen.screens.first?.safeAreaInsets.top ?? 0) > 0 }
  private var drawnOff: Bool { mode == NotchDisplayMode.menuBarOnly.rawValue && !hardware }

  var body: some View {
    let pair = ActivitySamples.pair(samples, step: step)
    let inNotch = placement != ActivityPlacement.menuBar.rawValue && !drawnOff ? pair : (left: nil, right: nil)
    let live = placement != ActivityPlacement.notch.rawValue ? pair.left.map(liveState) : nil

    ZStack(alignment: .top) {
      LinearGradient(colors: [Color(hex: 0x3b4a8c), Color(hex: 0x2a7f8f)], startPoint: .topLeading, endPoint: .bottomTrailing)
      Color.black.opacity(0.28).frame(height: Self.barHeight)
      if !drawnOff { notch(inNotch) }
      menuBar(live)
      if let live {
        LiveActivityCard(state: live)
          .frame(width: 250)
          .background(Color(hex: 0x1c1c1e), in: .rect(cornerRadius: 14))
          .environment(\.colorScheme, .dark).environment(\.look, .standard)
          .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomTrailing)
          .padding(8)
      }
      Text(drawnOff ? "No notch is drawn on this display" : "Sample activities")
        .font(.caption).foregroundStyle(.white.opacity(0.75))
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomLeading)
        .padding(10)
    }
    .frame(height: 122)
    .clipShape(.rect(cornerRadius: 14))
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(pair.left.map { "Preview of the notch: \($0.restLine)" } ?? "Preview of the notch, with no activity")
    .onReceive(NotificationCenter.default.publisher(for: UserDefaults.didChangeNotification, object: AppDefaults.store).receive(on: RunLoop.main)) { _ in
      kinds = ActivityKind.allCases.filter { AppDefaults.shows($0) }
    }
    // Goes on only while the pane is on screen.
    .task {
      while !Task.isCancelled {
        try? await Task.sleep(for: .seconds(2.5))
        step += 1
      }
    }
  }

  private func notch(_ pair: (left: Activity?, right: Activity?)) -> some View {
    let geometry = NotchGeometry(hardware: hardware, width: artificialNotchWidth, height: Self.barHeight)
    let layout = NotchController.restLayout(pair, waiting: true, line: line, notchHeight: geometry.height)
    let shape = NotchShape(ear: 6, radius: 15)
    // The two sides can differ, so the shape is moved until the camera's zone is in the middle.
    return shape.fill(.black)
      .frame(width: geometry.width + layout.leading + layout.trailing, height: layout.height)
      .overlay(alignment: .top) { NotchRestContent(pair: pair, needs: Self.needs, layout: layout, notch: geometry) }
      .clipShape(shape)
      .offset(x: (layout.trailing - layout.leading) / 2)
      .environment(\.colorScheme, .dark).environment(\.look, .standard)
  }

  // The right end of the menu bar: the system's compact Live Activity and Git Atlas' own item.
  private func menuBar(_ live: LiveActivityState?) -> some View {
    HStack(spacing: 8) {
      if let live {
        HStack(spacing: 4) {
          Image(systemName: live.symbol).foregroundStyle(liveTintColor(live.tint))
          if let count = live.count { Text(count).monospacedDigit() }
        }
        .padding(.horizontal, 7).frame(height: 20)
        .background(.black, in: .capsule)
      }
      if menuBarItem { Image("MenuBarGlyph") }
    }
    .font(.system(size: 11, weight: .semibold)).foregroundStyle(.white)
    .frame(maxWidth: .infinity, alignment: .trailing)
    .frame(height: Self.barHeight)
    .padding(.trailing, 10)
  }
}
