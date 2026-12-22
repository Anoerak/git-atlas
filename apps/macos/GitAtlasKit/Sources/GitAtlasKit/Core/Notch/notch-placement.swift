import Foundation

// What the notch UI needs to know about a display. The values change with the scaled mode and with the lid, so they are read
// again on every display change and never cached.
public struct ScreenMetrics: Equatable, Sendable {
  public var frame: CGRect
  // Above zero when the display has a camera housing.
  public var safeAreaTop: CGFloat
  public var leftAuxWidth: CGFloat
  public var rightAuxWidth: CGFloat
  // frame.maxY minus visibleFrame.maxY: zero when the menu bar is hidden.
  public var menuBarHeight: CGFloat

  public init(frame: CGRect, safeAreaTop: CGFloat, leftAuxWidth: CGFloat, rightAuxWidth: CGFloat, menuBarHeight: CGFloat) {
    self.frame = frame
    self.safeAreaTop = safeAreaTop
    self.leftAuxWidth = leftAuxWidth
    self.rightAuxWidth = rightAuxWidth
    self.menuBarHeight = menuBarHeight
  }
}

// The notch the UI extends (hardware) or draws itself (artificial).
public struct NotchGeometry: Equatable, Sendable {
  public var hardware: Bool
  public var width: CGFloat
  public var height: CGFloat

  public init(hardware: Bool, width: CGFloat, height: CGFloat) {
    self.hardware = hardware
    self.width = width
    self.height = height
  }
}

// Measured in spike 0: the hardware notch is 220 pt wide at both scaled modes and 38 pt or 32 pt tall; an external display has
// none, and the drawn one is as tall as that display's menu bar.
public let artificialNotchWidth: CGFloat = 220
public let fallbackNotchHeight: CGFloat = 32

public func notchGeometry(_ screen: ScreenMetrics) -> NotchGeometry {
  if screen.safeAreaTop > 0 {
    let gap = screen.frame.width - screen.leftAuxWidth - screen.rightAuxWidth
    let known = screen.leftAuxWidth > 0 && screen.rightAuxWidth > 0 && gap > 0
    return NotchGeometry(hardware: true, width: known ? gap : artificialNotchWidth, height: screen.safeAreaTop)
  }
  return NotchGeometry(hardware: false, width: artificialNotchWidth, height: screen.menuBarHeight > 0 ? screen.menuBarHeight : fallbackNotchHeight)
}

// The panel's frame in AppKit coordinates (origin at the bottom left): the notch zone stays centred on the display and the panel
// grows from it by `leading` to the left and `trailing` to the right, hanging from the top edge. A panel wider than the display
// is narrowed to it.
public func notchFrame(_ screen: ScreenMetrics, notch: NotchGeometry, leading: CGFloat, trailing: CGFloat, height: CGFloat) -> CGRect {
  var left = leading
  var right = trailing
  let room = screen.frame.width - notch.width
  if left + right > room, room > 0 {
    let scale = room / (left + right)
    left *= scale
    right *= scale
  }
  let top = min(height, screen.frame.height)
  return CGRect(x: screen.frame.midX - notch.width / 2 - left, y: screen.frame.maxY - top, width: notch.width + left + right, height: top)
}
