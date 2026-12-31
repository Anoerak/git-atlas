import AppKit
import SwiftUI

// One main window: the model the hub keeps for the window's value.
struct WindowRoot: View {
  let hub: AppHub
  let id: UUID
  let notch: NotchController
  @Environment(\.openWindow) private var openWindow

  var body: some View {
    if let model = hub.windows.first(where: { $0.id == id }) {
      RootView()
        .environment(model)
        .background(WindowTracker(hub: hub, model: model))
        .onAppear {
          hub.openWindow = { openWindow(id: "main", value: $0) }
          hub.openSaved(besides: model)
        }
        .task { notch.start() }
        .task { hub.updates.start() }
        #if DEBUG
        .task {
          guard !hub.launchOptionsApplied else { return }
          hub.launchOptionsApplied = true
          await LaunchOptions.apply(model, notch: notch)
        }
        #endif
    } else {
      Color.clear.onAppear { hub.adopt(id) }
    }
  }
}

// Gives a view outside the windows the model of the window in front.
struct FrontWindow<Content: View>: View {
  let hub: AppHub
  @ViewBuilder let content: Content

  var body: some View { content.environment(hub.front) }
}

// Tells the hub which NSWindow shows a model, when that one becomes the main window and when it closes.
private struct WindowTracker: NSViewRepresentable {
  let hub: AppHub
  let model: AppModel

  func makeNSView(context: Context) -> Probe { Probe(hub: hub, model: model) }
  func updateNSView(_ view: Probe, context: Context) {}

  final class Probe: NSView {
    private let hub: AppHub
    private let model: AppModel
    private var observers: [NSObjectProtocol] = []

    init(hub: AppHub, model: AppModel) {
      self.hub = hub
      self.model = model
      super.init(frame: .zero)
    }

    required init?(coder: NSCoder) { fatalError("not used") }

    override func viewDidMoveToWindow() {
      super.viewDidMoveToWindow()
      observers.forEach(NotificationCenter.default.removeObserver)
      observers = []
      guard let window else { return }
      // Not while SwiftUI is still building the view.
      Task { @MainActor in hub.shown(model, in: window) }
      observers = [
        NotificationCenter.default.addObserver(forName: NSWindow.didBecomeMainNotification, object: window, queue: .main) { [hub, model, weak window] _ in
          MainActor.assumeIsolated { if let window { hub.shown(model, in: window) } }
        },
        NotificationCenter.default.addObserver(forName: NSWindow.willCloseNotification, object: window, queue: .main) { [hub, model] _ in
          MainActor.assumeIsolated { hub.closed(model) }
        },
      ]
    }
  }
}
