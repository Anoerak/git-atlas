import GitAtlasKit
import Observation

// What one window shows of the pull requests and the inbox: the choice, the filters and the open panel. The data is the app's,
// in GitHubModel.
@Observable
final class PageState {
  var prView = PrView()
  var pullsFilter = ""
  var selectedPull: String?
  // The file whose diff the panel shows, or nil for the conversation.
  var openPullFile: String?
  var pullPanelOpen = true
  // An edit or a deletion asked for on the page of this window.
  var commentRequest: CommentRequest?
  var notificationView = NotificationView()
  var inboxFilter = ""
  var showHiddenThreads = false
  var selectedThread: String?
  // Counted up when a selection made elsewhere has to be scrolled to.
  var revealTick = 0
}
