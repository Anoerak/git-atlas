#if DEBUG
import AppKit
import GitAtlasKit
import SwiftUI

// Debug builds only: GITATLAS_RENDER_WIDGETS=<folder> draws every widget from the snapshot the app wrote, in both appearances, into PNG files.
// The views are the ones the extension shows; only the card behind them is a stand-in for the system's.
@MainActor
enum WidgetRenderer {
  private static let small = CGSize(width: 170, height: 170)
  private static let medium = CGSize(width: 364, height: 170)
  private static let large = CGSize(width: 364, height: 382)

  static func render(_ snapshot: WidgetSnapshot, to directory: String, now: Date) {
    try? FileManager.default.createDirectory(atPath: directory, withIntermediateDirectories: true)
    let repo = snapshot.repos.first
    let stopped = snapshot.repos.first { $0.operation != nil }
    let checks = snapshot.checks.first
    let pieces: [(String, CGSize, AnyView)] = [
      ("branch-small", small, AnyView(BranchSmallView(repo: repo))),
      ("branch-medium", medium, AnyView(BranchMediumView(repo: repo, now: now))),
      ("needs-small", small, AnyView(NeedsSmallView(snapshot: snapshot, now: now))),
      ("pulls-medium", medium, AnyView(PullsMediumView(snapshot: snapshot, now: now))),
      ("checks-small", small, AnyView(ChecksSmallView(checks: checks, now: now))),
      ("checks-medium", medium, AnyView(ChecksMediumView(checks: checks, now: now))),
      ("rebase-small", small, AnyView(RebaseSmallView(repo: stopped))),
      ("inbox-medium", medium, AnyView(InboxMediumView(snapshot: snapshot, now: now))),
      ("graph-large", large, AnyView(GraphLargeView(repo: repo, snapshot: snapshot, now: now))),
    ]
    for dark in [true, false] {
      for (name, size, view) in pieces {
        let card = view.padding(16).frame(width: size.width, height: size.height, alignment: .topLeading)
          .background(RoundedRectangle(cornerRadius: 22).fill(Color(white: dark ? 0.17 : 0.97)))
          .environment(\.colorScheme, dark ? .dark : .light).environment(\.widgetLinks, false)
        let renderer = ImageRenderer(content: card)
        renderer.scale = 2
        guard let tiff = renderer.nsImage?.tiffRepresentation, let png = NSBitmapImageRep(data: tiff)?.representation(using: .png, properties: [:]) else { continue }
        try? png.write(to: URL(fileURLWithPath: "\(directory)/\(name)-\(dark ? "dark" : "light").png"))
      }
    }
  }
}
#endif
