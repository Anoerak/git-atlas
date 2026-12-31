import Foundation
import Testing

@testable import GitAtlasKit

private func store() -> UserDefaults {
  let name = "window-layout-\(UUID().uuidString)"
  let store = UserDefaults(suiteName: name)!
  store.removePersistentDomain(forName: name)
  return store
}

@Suite struct WindowLayoutTests {
  @Test func readsTheListFromBeforeWindowsAsOneWindow() {
    let defaults = store()
    defaults.set(["/a", "/b"], forKey: "repositories")
    defaults.set("/b", forKey: "selectedRepository")
    #expect(WindowLayout.saved(in: defaults) == [WindowLayout(paths: ["/a", "/b"], selected: "/b")])
  }

  @Test func savesEachWindowAndLeavesTheEmptyOnesOut() {
    let defaults = store()
    defaults.set(["/old"], forKey: "repositories")
    let windows = [WindowLayout(paths: ["/a"], selected: "/a"), WindowLayout(), WindowLayout(paths: ["/b", "/c"])]
    WindowLayout.save(windows, in: defaults)
    #expect(WindowLayout.saved(in: defaults) == [windows[0], windows[2]])
  }

  @Test func doesNotBringBackTheOldListOnceEveryWindowIsEmpty() {
    let defaults = store()
    defaults.set(["/old"], forKey: "repositories")
    WindowLayout.save([WindowLayout()], in: defaults)
    #expect(WindowLayout.saved(in: defaults) == [])
  }

  @Test func opensOnlyWhatIsStillThereAndARepositoryOnce() {
    let saved = [
      WindowLayout(paths: ["/a", "/gone"], selected: "/gone"),
      WindowLayout(paths: ["/a"], selected: "/a"),
      WindowLayout(paths: ["/b", "/a", "/c"], selected: "/c"),
    ]
    let usable = WindowLayout.usable(saved) { $0 != "/gone" }
    #expect(usable == [WindowLayout(paths: ["/a"], selected: "/a"), WindowLayout(paths: ["/b", "/c"], selected: "/c")])
  }

  @Test func forgetsAClosedWindowOnlyWhileAnotherStaysOpen() {
    #expect(WindowLayout.forgetsClosedWindow(quitting: false, others: 1))
    #expect(!WindowLayout.forgetsClosedWindow(quitting: false, others: 0))
    #expect(!WindowLayout.forgetsClosedWindow(quitting: true, others: 1))
  }
}
