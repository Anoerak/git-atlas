// Moves the real pointer along a path with CGEvents and puts it back. Needs the Accessibility permission of the
// process that runs it; if it is not granted the events are dropped and the panel logs nothing.
// Run: swiftc drive-pointer.swift -o /tmp/drive-pointer && /tmp/drive-pointer 900
import CoreGraphics
import Foundation
import ApplicationServices

let cx = Double(CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "900") ?? 900
let home = CGEvent(source: nil)?.location ?? .zero
print("AX trusted:", AXIsProcessTrusted(), "start", home)
func move(_ x: Double, _ y: Double) {
  CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: CGPoint(x: x, y: y), mouseButton: .left)?.post(tap: .cghidEventTap)
  usleep(40_000)
}
func glide(_ from: (Double, Double), _ to: (Double, Double), _ n: Int = 12) {
  for i in 1...n { let t = Double(i) / Double(n); move(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t) }
}
sleep(2)
glide((cx, 400), (cx, 60))     // down from the desktop to just under the menu bar
glide((cx, 60), (cx, 30))      // into the panel (the panel is y 0 to 38)
glide((cx, 30), (cx, 3))       // up against the top edge
let down = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown, mouseCursorPosition: CGPoint(x: cx, y: 20), mouseButton: .left)
down?.post(tap: .cghidEventTap); usleep(60_000)
CGEvent(mouseEventSource: nil, mouseType: .leftMouseUp, mouseCursorPosition: CGPoint(x: cx, y: 20), mouseButton: .left)?.post(tap: .cghidEventTap)
sleep(1)
glide((cx, 3), (cx + 400, 300)) // out of the panel, to the side
sleep(1)
CGWarpMouseCursorPosition(home)
print("driver done, pointer put back at", home)
