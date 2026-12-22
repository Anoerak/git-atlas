import ActivityKit

// Shared by the app and the widget extension.
struct SpikeAttributes: ActivityAttributes {
  struct ContentState: Codable, Hashable {
    var label: String
    var done: Int
    var total: Int
  }
  var repo: String
}
