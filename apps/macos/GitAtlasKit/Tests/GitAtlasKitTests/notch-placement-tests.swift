import Foundation
import Testing

@testable import GitAtlasKit

// The built-in and ultrawide numbers are the ones spike 0 measured on this Mac (RESEARCH.md, section 1). The scaled-down mode has the
// measured 32 pt inset and a 220 pt notch; its auxiliary widths and menu bar height follow from those and were not read.
struct NotchPlacementTests {
  private let builtIn = ScreenMetrics(frame: CGRect(x: 0, y: 0, width: 1800, height: 1169), safeAreaTop: 38, leftAuxWidth: 790, rightAuxWidth: 790, menuBarHeight: 39)
  private let scaledDown = ScreenMetrics(frame: CGRect(x: 0, y: 0, width: 1512, height: 982), safeAreaTop: 32, leftAuxWidth: 646, rightAuxWidth: 646, menuBarHeight: 33)
  private let ultrawide = ScreenMetrics(frame: CGRect(x: 0, y: 0, width: 3440, height: 1440), safeAreaTop: 0, leftAuxWidth: 0, rightAuxWidth: 0, menuBarHeight: 30)

  @Test func hardwareNotchIsReadFromTheDisplay() {
    #expect(notchGeometry(builtIn) == NotchGeometry(hardware: true, width: 220, height: 38))
    #expect(notchGeometry(scaledDown) == NotchGeometry(hardware: true, width: 220, height: 32))
  }

  @Test func displayWithoutANotchGetsOneAsTallAsItsMenuBar() {
    #expect(notchGeometry(ultrawide) == NotchGeometry(hardware: false, width: 220, height: 30))
  }

  @Test func hiddenMenuBarFallsBackToAFixedHeight() {
    var hidden = ultrawide
    hidden.menuBarHeight = 0
    #expect(notchGeometry(hidden).height == fallbackNotchHeight)
  }

  @Test func notchWithoutAuxiliaryAreasKeepsTheKnownWidth() {
    var unknown = builtIn
    unknown.leftAuxWidth = 0
    unknown.rightAuxWidth = 0
    #expect(notchGeometry(unknown).width == artificialNotchWidth)
  }

  @Test func theZoneStaysCentredWhateverGrowsAroundIt() {
    let notch = notchGeometry(builtIn)
    let rest = notchFrame(builtIn, notch: notch, leading: 0, trailing: 50, height: 38)
    #expect(rest == CGRect(x: 790, y: 1131, width: 270, height: 38))
    let open = notchFrame(builtIn, notch: notch, leading: 230, trailing: 230, height: 380)
    #expect(open == CGRect(x: 560, y: 789, width: 680, height: 380))
    #expect(open.midX == builtIn.frame.midX)
  }

  @Test func theFrameHangsFromTheTopOfADisplayThatIsNotAtTheOrigin() {
    let second = ScreenMetrics(frame: CGRect(x: 1800, y: -271, width: 3440, height: 1440), safeAreaTop: 0, leftAuxWidth: 0, rightAuxWidth: 0, menuBarHeight: 30)
    let frame = notchFrame(second, notch: notchGeometry(second), leading: 0, trailing: 0, height: 30)
    #expect(frame.maxY == second.frame.maxY)
    #expect(frame.midX == second.frame.midX)
  }

  @Test func aPanelWiderThanTheDisplayIsNarrowedToIt() {
    let small = ScreenMetrics(frame: CGRect(x: 0, y: 0, width: 500, height: 800), safeAreaTop: 0, leftAuxWidth: 0, rightAuxWidth: 0, menuBarHeight: 24)
    let frame = notchFrame(small, notch: notchGeometry(small), leading: 230, trailing: 230, height: 380)
    #expect(frame.width <= small.frame.width)
    #expect(frame.midX == small.frame.midX)
    #expect(frame.minX >= small.frame.minX)
  }
}
