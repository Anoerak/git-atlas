import CoreServices
import Foundation

// Calls `onChange` once after a repository has been quiet for `debounce` seconds following a change to its work tree
// or to the files in .git that hold its state. Spike 0 measured why: one `git commit` makes 26 events and a branch
// switch about 3,000, and git reading its own state must not count (the app reads with GIT_OPTIONAL_LOCKS=0).
//
// The stream keeps the watcher alive, so call `stop()` when done.
public final class RepoWatcher: @unchecked Sendable {
  private let queue = DispatchQueue(label: "git-atlas.repo-watcher")
  private let gitDir: String
  private let debounce: TimeInterval
  private let onChange: @Sendable () -> Void
  private var stream: FSEventStreamRef?
  private var pending: DispatchWorkItem?

  // The folders are resolved first: FSEvents reports real paths, and /var is a link to /private/var.
  // realpath, not URL.resolvingSymlinksInPath, which strips the /private that FSEvents keeps.
  public init(worktree: String, gitDir: String, debounce: TimeInterval = 0.2, onChange: @escaping @Sendable () -> Void) {
    func real(_ path: String) -> String {
      guard let resolved = realpath(path, nil) else { return path }
      defer { free(resolved) }
      return String(cString: resolved)
    }
    self.gitDir = real(gitDir)
    self.debounce = debounce
    self.onChange = onChange
    let root = real(worktree)
    let inside = self.gitDir.hasPrefix(root + "/")
    start(inside ? [root] : [root, self.gitDir])
  }

  public func stop() {
    queue.sync {
      pending?.cancel()
      pending = nil
      guard let stream else { return }
      FSEventStreamStop(stream)
      FSEventStreamInvalidate(stream)
      FSEventStreamRelease(stream)
      self.stream = nil
    }
  }

  private func start(_ paths: [String]) {
    var context = FSEventStreamContext(version: 0, info: Unmanaged.passRetained(self).toOpaque(), retain: nil, release: { Unmanaged<RepoWatcher>.fromOpaque($0!).release() }, copyDescription: nil)
    let callback: FSEventStreamCallback = { _, info, count, paths, flags, _ in
      let watcher = Unmanaged<RepoWatcher>.fromOpaque(info!).takeUnretainedValue()
      let list = unsafeBitCast(paths, to: NSArray.self) as! [String]
      let lost = UInt32(kFSEventStreamEventFlagMustScanSubDirs | kFSEventStreamEventFlagUserDropped | kFSEventStreamEventFlagKernelDropped)
      for i in 0..<count where flags[i] & lost != 0 || isRelevantChange(list[i], gitDir: watcher.gitDir) {
        watcher.changed()
        return
      }
    }
    let flags = UInt32(kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagUseCFTypes)
    guard let created = FSEventStreamCreate(nil, callback, &context, paths as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), 0.05, flags) else {
      Unmanaged<RepoWatcher>.passUnretained(self).release()
      return
    }
    stream = created
    FSEventStreamSetDispatchQueue(created, queue)
    FSEventStreamStart(created)
  }

  // Runs on the watcher's queue, one burst at a time: each event moves the end of the quiet period.
  private func changed() {
    pending?.cancel()
    let item = DispatchWorkItem { [onChange] in onChange() }
    pending = item
    queue.asyncAfter(deadline: .now() + debounce, execute: item)
  }
}

public extension RepoWatcher {
  // Finds the work tree and the git directory from any folder inside the repository.
  static func watch(_ git: GitRunner, debounce: TimeInterval = 0.2, onChange: @escaping @Sendable () -> Void) async -> RepoWatcher? {
    guard let top = await git.probe(["rev-parse", "--show-toplevel"])?.trimmingCharacters(in: .whitespacesAndNewlines), !top.isEmpty,
      let dir = await absoluteGitDir(git) else { return nil }
    return RepoWatcher(worktree: top, gitDir: dir, debounce: debounce, onChange: onChange)
  }
}
