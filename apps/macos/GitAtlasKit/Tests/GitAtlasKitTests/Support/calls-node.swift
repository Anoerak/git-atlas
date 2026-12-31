import Foundation
import Testing

// A test that calls node blocks its thread until node is done, so such tests run on threads of their own. On Swift's shared pool they
// delay every other test's next step, by up to 18 seconds on a busy 8 core Mac.
struct CallsNode: TestTrait, SuiteTrait, TestScoping {
  @TaskLocal static var active = false
  var isRecursive: Bool { true }

  func provideScope(for test: Test, testCase: Test.Case?, performing function: @Sendable () async throws -> Void) async throws {
    try await CallsNode.$active.withValue(true) {
      try await withTaskExecutorPreference(NodeThreads.shared) { try await function() }
    }
  }
}

extension Trait where Self == CallsNode {
  static var callsNode: Self { Self() }
}

private final class NodeThreads: TaskExecutor {
  static let shared = NodeThreads()

  private let queue: OperationQueue = {
    let queue = OperationQueue()
    queue.maxConcurrentOperationCount = ProcessInfo.processInfo.activeProcessorCount
    return queue
  }()

  func enqueue(_ job: consuming ExecutorJob) {
    let job = UnownedJob(job)
    queue.addOperation { job.runSynchronously(on: self.asUnownedTaskExecutor()) }
  }
}
