import SwiftUI
import Testing
@testable import GitAtlasKit

struct LookTests {
  private let palettes = Look.allCases.compactMap { look in look.palette.map { (look, $0) } }

  @Test func onlyTheDefaultLookLeavesTheSystemsColours() {
    #expect(Look.standard.palette == nil)
    #expect(palettes.count == Look.allCases.count - 1)
    #expect(Look.allCases.map(\.rawValue) == ["default", "catppuccin-mocha", "catppuccin-latte", "nord", "dracula", "gruvbox"])
  }

  @Test func textAndStatusColoursCanBeReadOnEveryBackground() {
    let needed: [(LookRole, Double)] = [(.text, 4.5), (.strong, 4.5), (.dim, 4.5), (.muted, 3.5), (.accent, 3), (.passing, 3),
                                        (.failing, 3), (.running, 3), (.moved, 3), (.merged, 3)] + (0..<6).map { (.lane($0), 3.0) }
    for (look, palette) in palettes {
      for (role, ratio) in needed {
        let measured = LookPalette.contrast(palette.hex(role), palette.hex(.background))
        #expect(measured >= ratio, "\(look.rawValue) \(role) is \(measured)")
      }
    }
  }

  @Test func whiteTextCanBeReadOnTheAccent() {
    for (look, palette) in palettes {
      #expect(LookPalette.contrast(0xffffff, palette.hex(.accent)) >= 3, "\(look.rawValue)")
    }
  }

  @Test func aLightPaletteIsLightAndTheOthersDark() {
    for (look, palette) in palettes {
      let light = LookPalette.contrast(palette.hex(.background), 0x000000) > LookPalette.contrast(palette.hex(.background), 0xffffff)
      #expect(light == !palette.dark, "\(look.rawValue)")
      #expect(palette.dark == (look != .catppuccinLatte))
    }
  }

  @Test func mixingAndContrast() {
    #expect(LookPalette.mix(0x2e3440, 0x000000, 25) == 0x232730)
    #expect(LookPalette.mix(0x102030, 0xffffff, 0) == 0x102030)
    #expect(LookPalette.mix(0x102030, 0xffffff, 100) == 0xffffff)
    #expect(abs(LookPalette.contrast(0x000000, 0xffffff) - 21) < 0.001)
    #expect(LookPalette.contrast(0x777777, 0x777777) == 1)
  }

  @MainActor @Test func aColourFollowsTheLookOfTheView() {
    let color = Color.look(.text, else: Color(.sRGB, red: 1, green: 0, blue: 0))
    var environment = EnvironmentValues()
    #expect(color.resolve(in: environment).red == 1)
    environment.look = .nord
    let nord = color.resolve(in: environment)
    #expect(abs(nord.red - 0xd8 / 255.0) < 0.01 && abs(nord.blue - 0xe9 / 255.0) < 0.01)
  }
}

struct AppIconStyleTests {
  @Test func onlyTheDefaultKeepsTheShippedIcon() {
    #expect(AppIconStyle.standard.image() == nil)
    for style in AppIconStyle.allCases where style != .standard { #expect(style.image() != nil, "\(style.rawValue)") }
  }

  // The picture drawn at 1024, read back where the artwork has known things.
  @Test func theMarkSitsOnItsTileInTheStylesColours() throws {
    for style in AppIconStyle.allCases {
      guard let image = style.image(), let colours = style.colours else { continue }
      let picture = try #require(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 1024, pixelsHigh: 1024, bitsPerSample: 8,
                                                  samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
                                                  bytesPerRow: 0, bitsPerPixel: 0)?.retagging(with: .sRGB))
      NSGraphicsContext.saveGraphicsState()
      NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: picture)
      image.draw(in: NSRect(x: 0, y: 0, width: 1024, height: 1024))
      NSGraphicsContext.restoreGraphicsState()
      // A commit's centre on the grid of 256, on the canvas of 1024.
      func canvas(_ x: Double, _ y: Double) -> (Int, Int) {
        let scale = 3.6 * 824 / 1024
        return (Int(512 + (x - 128) * scale), Int(512 + (y - 128) * scale))
      }
      func seen(_ point: (Int, Int)) -> UInt32 {
        let colour = picture.colorAt(x: point.0, y: point.1)!
        return [colour.redComponent, colour.greenComponent, colour.blueComponent].reduce(0) { $0 << 8 | UInt32(($1 * 255).rounded()) }
      }
      func near(_ a: UInt32, _ b: UInt32) -> Bool { [16, 8, 0].allSatisfy { abs(Int((a >> $0) & 0xff) - Int((b >> $0) & 0xff)) <= 3 } }
      #expect(near(seen(canvas(88, 52)), colours.trunk), "\(style.rawValue) trunk \(String(seen(canvas(88, 52)), radix: 16))")
      #expect(near(seen(canvas(170, 160)), colours.branch), "\(style.rawValue) branch")
      #expect(near(seen((512, 108)), colours.top), "\(style.rawValue) top \(String(seen((512, 108)), radix: 16))")
      #expect(picture.colorAt(x: 20, y: 20)!.alphaComponent == 0, "\(style.rawValue) corner")
    }
  }
}

struct LookPageTests {
  @Test func theConversationPageTakesTheLooksColours() throws {
    let nord = try #require(Look.nord.palette)
    let page = pullPageCSS(dark: true, palette: nord)
    #expect(page.contains("body { margin: 0; background: #2e3440; color: #d8dee9;"))
    #expect(page.contains(".boxhead { background: #232730;"))
    #expect(!page.contains("#0d1117"))
    let own = pullPageCSS(dark: true)
    #expect(own.contains("background: #0d1117; color: #f0f6fc;") && own.contains(".ok { background: #3fb950; }"))
  }
}
