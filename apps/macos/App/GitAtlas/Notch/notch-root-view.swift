import GitAtlasKit
import SwiftUI

// The panel's content: the black shape, grown from the notch zone, with the rest badge or the open view in it.
struct NotchRootView: View {
  let model: NotchModel
  let controller: NotchController
  @Environment(AppModel.self) private var app

  private var drawn: NotchLayout { model.drawn }
  private var width: CGFloat { model.geometry.width + drawn.leading + drawn.trailing }
  // A hardware notch at rest is not redrawn: the real one is already black.
  private var visible: Bool { model.isOpen || drawn.leading > 1 || drawn.trailing > 0 || !model.geometry.hardware }
  private var shape: NotchShape { NotchShape(ear: model.isOpen ? NotchShape.openEar : 6, radius: model.isOpen ? 24 : 15) }

  var body: some View {
    ZStack(alignment: .topLeading) {
      if visible {
        shape.fill(.black)
          .frame(width: width, height: drawn.height)
          .overlay(alignment: .topLeading) { content }
          .clipShape(shape)
          .offset(x: model.panelLeading - drawn.leading)
      }
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    .ignoresSafeArea()
    .environment(\.colorScheme, .dark)
  }

  @ViewBuilder private var content: some View {
    if model.isOpen {
      if let card = app.activity.activity(id: model.card) {
        NotchActivityCard(activity: card, model: model, controller: controller)
          .frame(width: fullWidth, height: fullHeight, alignment: .topLeading)
          .transition(.opacity)
      } else {
        NotchOpenView(model: model, controller: controller)
          .frame(width: fullWidth, height: fullHeight, alignment: .topLeading)
          .transition(.opacity)
      }
    } else if drawn.trailing > 0 || drawn.leading > 1 {
      let pair = app.activity.compact
      let lined = drawn.height > model.geometry.height
      VStack(spacing: 0) {
        HStack(spacing: 0) {
          Group { if let left = pair.left { ActivityFlank(activity: left, showCount: pair.right != nil) } }.padding(.leading, 14).frame(width: drawn.leading, alignment: .leading)
          Color.clear.frame(width: model.geometry.width)
          // Room between the content and the curved edge, which cuts in at the bottom.
          rightFlank(pair).padding(.trailing, 14).frame(width: drawn.trailing, alignment: .trailing)
        }
        .frame(height: lined ? model.geometry.height : drawn.height)
        if lined, let left = pair.left {
          NotchRestLine(text: left.restLine).frame(height: drawn.height - model.geometry.height).padding(.horizontal, 18)
        }
      }
      .frame(width: width)
    }
  }

  @ViewBuilder private func rightFlank(_ pair: (left: Activity?, right: Activity?)) -> some View {
    if let right = pair.right {
      ActivityFlank(activity: right, showCount: true)
    } else if let left = pair.left {
      if let count = left.count { FlankCount(activity: left, count: count) }
    } else if app.github.isSignedIn, app.github.attention.total > 0 {
      RestBadge(count: app.github.attention.total)
        .help("\(app.github.attention.total) \(app.github.attention.total == 1 ? "thing needs" : "things need") you")
    }
  }

  // The open content is laid out for the final size, so it does not reflow while the shape grows.
  private var fullWidth: CGFloat { model.geometry.width + 2 * controller.openLayoutSide }
  private var fullHeight: CGFloat { controller.openLayoutHeight }
}

// The rest state when something needs you: a dot and how many.
private struct RestBadge: View {
  let count: Int

  var body: some View {
    HStack(spacing: 6) {
      Circle().fill(Theme.failing).frame(width: 7, height: 7)
      Text("\(count)").font(.system(size: 13, weight: .bold)).foregroundStyle(.white)
    }
  }
}
