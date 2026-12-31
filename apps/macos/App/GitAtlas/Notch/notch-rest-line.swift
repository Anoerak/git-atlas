import AppKit
import SwiftUI

// The activity in words under the resting notch. Text that does not fit rolls past, as in the Linux bar. Core Animation moves it,
// so the app does no work for each frame.
struct NotchRestLine: NSViewRepresentable {
  let text: String

  func makeNSView(context: Context) -> RollingLine { RollingLine() }
  func updateNSView(_ view: RollingLine, context: Context) { view.text = text }
}

final class RollingLine: NSView {
  var text = "" {
    didSet {
      guard text != oldValue else { return }
      setAccessibilityLabel(text)
      needsLayout = true
    }
  }
  private let label = CATextLayer()
  private var placed: (text: String, size: CGSize)?

  override init(frame: NSRect) {
    super.init(frame: frame)
    wantsLayer = true
    layer?.masksToBounds = true
    label.truncationMode = .end
    layer?.addSublayer(label)
    setAccessibilityElement(true)
    setAccessibilityRole(.staticText)
  }

  required init?(coder: NSCoder) { fatalError("not used") }

  // A window that comes back has lost the animation, and another screen may have another scale.
  override func viewDidMoveToWindow() { replace() }
  override func viewDidChangeBackingProperties() { replace() }

  private func replace() {
    placed = nil
    needsLayout = true
  }

  override func layout() {
    super.layout()
    guard placed?.text != text || placed?.size != bounds.size else { return }
    placed = (text, bounds.size)
    let line = NSAttributedString(string: text, attributes: [.font: NSFont.systemFont(ofSize: 12, weight: .medium), .foregroundColor: NSColor.white])
    let width = ceil(line.size().width)
    let height = ceil(line.size().height)
    let y = (bounds.height - height) / 2
    let still = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
    let rolls = width > bounds.width && !still
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    label.removeAllAnimations()
    label.contentsScale = window?.backingScaleFactor ?? 2
    label.string = line
    label.frame = CGRect(x: max(0, (bounds.width - width) / 2), y: y, width: rolls ? width : min(width, bounds.width), height: height)
    if rolls {
      // From past the right edge to past the left one, at the speed of the Linux bar.
      let roll = CABasicAnimation(keyPath: "position.x")
      roll.fromValue = bounds.width + width / 2
      roll.toValue = -width / 2
      roll.duration = max(6, Double(width) * 0.025)
      roll.repeatCount = .infinity
      roll.isRemovedOnCompletion = false
      label.add(roll, forKey: "roll")
    }
    CATransaction.commit()
  }
}
