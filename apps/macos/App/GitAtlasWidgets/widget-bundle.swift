import SwiftUI
import WidgetKit

@main
struct GitAtlasWidgetBundle: WidgetBundle {
  var body: some Widget {
    BranchWidget()
    NeedsWidget()
    PullsWidget()
    ChecksWidget()
    RebaseWidget()
    InboxWidget()
    GraphWidget()
    FetchAllControl()
    PullsControl()
    QuietControl()
    if #available(macOS 27.3, *) {
      GitAtlasLiveActivity()
    }
  }
}
