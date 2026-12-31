import AppKit
import GitAtlasKit
import Observation
import SwiftUI

// Owns the panel: puts it on the main display, opens and closes it from the pointer, and moves it when the displays change.
@MainActor
final class NotchController {
  let model = NotchModel()
  let hub: AppHub
  // The notch shows the window in front.
  var app: AppModel { hub.front }
  private let panel = NotchPanel()
  private let container = NotchContainer()
  private var screen = ScreenMetrics(frame: .zero, safeAreaTop: 0, leftAuxWidth: 0, rightAuxWidth: 0, menuBarHeight: 0)
  private var settle: Task<Void, Never>?
  private var opening: Task<Void, Never>?
  private var closing: Task<Void, Never>?
  private var shrinking: Task<Void, Never>?
  private var monitors: [Any] = []
  private var shownMode = AppDefaults.notchMode
  private var shownPlacement = AppDefaults.activitiesIn
  private var shownLine = AppDefaults.notchLine

  static let openSize = CGSize(width: 680, height: 380)
  static let expandedSize = CGSize(width: 800, height: 600)
  // How far the rest state reaches right of the notch when something needs you.
  static let flank: CGFloat = 64
  // A flank that carries an activity: its symbol and a count.
  static let activityFlank: CGFloat = 76
  // The height of the line of words under the resting notch.
  static let lineHeight: CGFloat = 20
  // The pointer has to rest this long outside the panel before it closes, and the displays this long without a change before it moves.
  static let closeDelay: Duration = .milliseconds(400)
  static let settleDelay: Duration = .milliseconds(2500)

  init(hub: AppHub) {
    self.hub = hub
    model.expanded = AppDefaults.store.bool(forKey: StoreKey.notchExpanded)
  }

  private var started = false
  #if DEBUG
  // Debug runs that screenshot the open panel keep it open, whatever is clicked meanwhile.
  var holdOpen = false
  #endif

  // Called when a window first appears; a second window opening later does nothing.
  func start() {
    guard !started else { return }
    started = true
    let host = NotchHostingView(rootView: FrontWindow(hub: hub) { NotchRootView(model: model, controller: self) })
    host.sizingOptions = []
    host.safeAreaRegions = []
    host.frame = container.bounds
    host.autoresizingMask = [.width, .height]
    container.addSubview(host)
    container.entered = { [weak self] in self?.pointerEntered() }
    container.exited = { [weak self] in self?.pointerExited() }
    panel.contentView = container
    panel.clicked = { [weak self] in self?.panelClicked() }
    panel.cancelled = { [weak self] in self?.close() }
    panel.typed = { [weak self] key in self?.pressed(key) ?? false }
    place("start")
    NotificationCenter.default.addObserver(forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main) { [weak self] _ in
      MainActor.assumeIsolated { self?.displaysChanged() }
    }
    NotificationCenter.default.addObserver(forName: UserDefaults.didChangeNotification, object: AppDefaults.store, queue: .main) { [weak self] _ in
      MainActor.assumeIsolated { self?.settingsChanged() }
    }
    // A click outside the open panel closes it, in this app or another.
    if let global = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseDown, handler: { [weak self] _ in
      MainActor.assumeIsolated { self?.clickedElsewhere() }
    }) { monitors.append(global) }
    if let local = NSEvent.addLocalMonitorForEvents(matching: .leftMouseDown, handler: { [weak self] event in
      MainActor.assumeIsolated { if event.window !== self?.panel { self?.clickedElsewhere() } }
      return event
    }) { monitors.append(local) }
    app.activity.notchState = { [weak self] in (self?.model.isOpen ?? false, self?.model.tab.surface) }
    watchAttention()
    watchArrivals()
  }

  // MARK: Placement

  // The main display is the one with the menu bar, which changes with the lid. The metrics are read afresh every time.
  private func place(_ why: String) {
    guard let main = NSScreen.screens.first else {
      panel.orderOut(nil)
      return
    }
    screen = ScreenMetrics(
      frame: main.frame, safeAreaTop: main.safeAreaInsets.top, leftAuxWidth: main.auxiliaryTopLeftArea?.width ?? 0,
      rightAuxWidth: main.auxiliaryTopRightArea?.width ?? 0, menuBarHeight: main.frame.maxY - main.visibleFrame.maxY)
    model.geometry = notchGeometry(screen)
    apply(model.isOpen ? openLayout : restLayout, animated: false)
    if drawnOff { panel.orderOut(nil) } else { panel.orderFrontRegardless() }
  }

  // "Menu bar item only" removes the notch the app draws itself; a hardware notch is always extended.
  private var drawnOff: Bool { AppDefaults.notchMode == .menuBarOnly && !model.geometry.hardware }

  // The activities take the flanks, the urgent one on the left; with none, the right flank says how many things need you.
  private var restLayout: NotchLayout {
    let waiting = app.github.isSignedIn && app.github.attention.total > 0
    return Self.restLayout(app.activity.compact, waiting: waiting, line: AppDefaults.notchLine, notchHeight: model.geometry.height)
  }

  // The preview in Settings asks for the same sizes.
  static func restLayout(_ pair: (left: Activity?, right: Activity?), waiting: Bool, line: Bool, notchHeight: CGFloat) -> NotchLayout {
    // With the line of words the flanks are even, so the line sits centred under the notch.
    if pair.left != nil, line {
      return NotchLayout(leading: activityFlank, trailing: activityFlank, height: notchHeight + lineHeight)
    }
    let trailing: CGFloat
    if pair.right != nil { trailing = activityFlank } else if let left = pair.left { trailing = left.count != nil ? flank : 0 } else { trailing = waiting ? flank : 0 }
    return NotchLayout(leading: pair.left != nil ? activityFlank : 0, trailing: trailing, height: notchHeight)
  }

  var openLayoutSide: CGFloat { openLayout.leading }
  var openLayoutHeight: CGFloat { openLayout.height }

  private var openLayout: NotchLayout {
    var size = model.expanded ? Self.expandedSize : Self.openSize
    if let card = app.activity.activity(id: model.card) { size = CGSize(width: NotchActivityCard.width, height: NotchActivityCard.height(for: card)) }
    let side = max(0, (min(size.width, screen.frame.width - 40) - model.geometry.width) / 2)
    return NotchLayout(leading: side, trailing: side, height: min(size.height, screen.frame.height - 80))
  }

  private func apply(_ layout: NotchLayout, animated: Bool) {
    let frame = notchFrame(screen, notch: model.geometry, leading: layout.leading, trailing: layout.trailing, height: layout.height)
    panel.setFrame(frame, display: true)
    model.panelLeading = layout.leading
    if animated { withAnimation(.spring(duration: 0.32, bounce: 0.12)) { model.drawn = layout } } else { model.drawn = layout }
  }

  private func displaysChanged() {
    settle?.cancel()
    settle = Task { [weak self] in
      try? await Task.sleep(for: Self.settleDelay)
      guard !Task.isCancelled else { return }
      self?.place("display change")
    }
  }

  // Any setting of the app fires this; only the ones that shape the notch matter here.
  private func settingsChanged() {
    let placement = AppDefaults.activitiesIn
    if placement != shownPlacement || AppDefaults.notchLine != shownLine {
      shownPlacement = placement
      shownLine = AppDefaults.notchLine
      if !model.isOpen { apply(restLayout, animated: true) }
    }
    let mode = AppDefaults.notchMode
    guard mode != shownMode else { return }
    shownMode = mode
    close()
    place("settings")
  }

  // The rest state grows flanks when something is going on or needs you; a card whose activity ended gives way to the tabs, and an open card
  // follows the height of its content.
  private func watchAttention() {
    withObservationTracking {
      _ = restLayout
      _ = app.activity.current.map(\.id)
      // An open card is as tall as its content, which can fill in after it opens (the checks of a pull request).
      _ = model.card.flatMap { app.activity.activity(id: $0) }.map { NotchActivityCard.height(for: $0) }
    } onChange: { [weak self] in
      Task { @MainActor in
        guard let self else { return }
        if !self.model.isOpen { self.apply(self.restLayout, animated: true) }
        if let id = self.model.card, self.app.activity.activity(id: id) == nil { self.hideCard() }
        else if self.model.isOpen, self.model.card != nil { self.apply(self.openLayout, animated: true) }
        self.watchAttention()
      }
    }
  }

  // Something new wants a look: the notch opens on its card for a few seconds, unless it is already open.
  private func watchArrivals() {
    withObservationTracking {
      _ = app.activity.arrivalTick
    } onChange: { [weak self] in
      Task { @MainActor in
        self?.arrived()
        self?.watchArrivals()
      }
    }
  }

  private func arrived() {
    guard AppDefaults.activitiesIn != .menuBar, !drawnOff, !model.isOpen, let item = app.activity.arrival else { return }
    model.card = item.id
    open(pinned: false)
    let hold = ActivityCenter.holdOverride ?? item.lasts ?? 4
    closing?.cancel()
    closing = Task { [weak self] in
      try? await Task.sleep(for: .seconds(hold))
      guard !Task.isCancelled, let self, !self.model.pinned, !self.panel.frame.contains(NSEvent.mouseLocation) else { return }
      self.close()
    }
  }

  // MARK: Pointer

  private var restFrame: CGRect {
    notchFrame(screen, notch: model.geometry, leading: restLayout.leading, trailing: restLayout.trailing, height: restLayout.height)
  }

  private func pointerEntered() {
    closing?.cancel()
    guard !model.isOpen, AppDefaults.notchOpenOn == .hover, restFrame.contains(NSEvent.mouseLocation) else { return }
    opening?.cancel()
    opening = Task { [weak self] in
      try? await Task.sleep(for: .milliseconds(AppDefaults.hoverDelay))
      guard !Task.isCancelled else { return }
      self?.open(pinned: false)
    }
  }

  private func pointerExited() {
    opening?.cancel()
    guard model.isOpen, !model.pinned else { return }
    closing?.cancel()
    closing = Task { [weak self] in
      try? await Task.sleep(for: Self.closeDelay)
      guard !Task.isCancelled else { return }
      self?.close()
    }
  }

  // A click on a notch that shows a stopped operation opens the Changes tab of that repository, where the files in conflict come first.
  private func panelClicked() {
    closing?.cancel()
    if !model.isOpen {
      if let item = app.activity.compact.left, item.kind == .operation, let path = item.repoPath {
        hub.select(path)
        model.tab = .changes
      }
      open(pinned: true)
    } else if !model.pinned { pin() }
  }

  private func clickedElsewhere() {
    #if DEBUG
    if holdOpen { return }
    #endif
    guard model.isOpen, model.pinned, !panel.frame.contains(NSEvent.mouseLocation) else { return }
    close()
  }

  // MARK: States

  func open(pinned: Bool) {
    opening?.cancel()
    closing?.cancel()
    shrinking?.cancel()
    guard !drawnOff else { return }
    model.isOpen = true
    model.pinned = pinned
    // The panel takes its full size at once and the shape grows inside it.
    let layout = openLayout
    let frame = notchFrame(screen, notch: model.geometry, leading: layout.leading, trailing: layout.trailing, height: layout.height)
    panel.setFrame(frame, display: true)
    model.panelLeading = layout.leading
    withAnimation(.spring(duration: 0.34, bounce: 0.14)) { model.drawn = layout }
    if pinned { pin() }
  }

  private func pin() {
    model.pinned = true
    panel.wantsKey = true
    panel.makeKey()
  }

  func close() {
    opening?.cancel()
    closing?.cancel()
    guard model.isOpen else { return }
    model.isOpen = false
    model.pinned = false
    model.card = nil
    panel.wantsKey = false
    panel.resignKey()
    withAnimation(.spring(duration: 0.3, bounce: 0)) { model.drawn = restLayout }
    shrinking = Task { [weak self] in
      try? await Task.sleep(for: .milliseconds(380))
      guard !Task.isCancelled, let self, !self.model.isOpen else { return }
      self.apply(self.restLayout, animated: false)
    }
  }

  // A card replaces the tabs for one activity, and the panel takes the card's size.
  func showCard(_ id: String) {
    model.card = id
    if model.isOpen { apply(openLayout, animated: true) }
  }

  func hideCard() {
    model.card = nil
    guard model.isOpen else { return }
    if model.pinned || panel.frame.contains(NSEvent.mouseLocation) { apply(openLayout, animated: true) } else { close() }
  }

  // The graph tab can grow into the 800 × 600 layout; the choice is remembered.
  func toggleExpanded() {
    model.expanded.toggle()
    AppDefaults.store.set(model.expanded, forKey: StoreKey.notchExpanded)
    guard model.isOpen else { return }
    let layout = openLayout
    apply(layout, animated: true)
  }
}
