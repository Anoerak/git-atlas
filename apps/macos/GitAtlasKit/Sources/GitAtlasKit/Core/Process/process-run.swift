import Foundation

// Timeouts need a serial queue of their own. A global queue gets no thread while Swift tasks are queued up, so a timeout set there
// waits for the whole backlog.
let processTimeouts = DispatchQueue(label: "git-atlas.process-timeouts")

final class Child: @unchecked Sendable {
  let process = Process()
  private let lock = NSLock()
  private var expired = false
  // Whether it was stopped for taking too long.
  var timedOut: Bool { lock.withLock { expired } }
  func stop() { if process.isRunning { process.terminate() } }
  func expire() {
    lock.withLock { expired = true }
    stop()
  }
}

// One run of a process. No thread waits for it: the output is read by handlers that run when there is data, and the caller resumes once the
// process has exited and both pipes have reached their end. A thread blocked per call used up the dispatch pool under load, and the
// readers then never got to run (a full test run hung on it).
final class Execution: @unchecked Sendable {
  private let child: Child
  private let limit: Int
  // With one, a pipe that something the process started still holds open is given up on that long after the exit.
  private let grace: TimeInterval?
  private let lock = NSLock()
  private var out = Data(), err = Data()
  // The exit, the end of the output and the end of the error output.
  private var remaining = 3
  private var timer: DispatchWorkItem?
  private var readers: [FileHandle] = []
  private var resume: ((Result<(Int32, String, String), Error>) -> Void)?

  init(_ child: Child, limit: Int, grace: TimeInterval? = nil, resume: @escaping (Result<(Int32, String, String), Error>) -> Void) {
    self.child = child
    self.limit = limit
    self.grace = grace
    self.resume = resume
  }

  func start(stdin: String?, timeout: TimeInterval) {
    let process = child.process
    let outPipe = Pipe(), errPipe = Pipe(), inPipe = Pipe()
    process.standardOutput = outPipe
    process.standardError = errPipe
    process.standardInput = inPipe
    process.terminationHandler = { [self] _ in exited() }
    do { try process.run() } catch {
      process.terminationHandler = nil
      finish(.failure(error))
      return
    }
    lock.withLock { readers = [outPipe.fileHandleForReading, errPipe.fileHandleForReading] }
    read(outPipe.fileHandleForReading, isError: false)
    read(errPipe.fileHandleForReading, isError: true)
    let input = inPipe.fileHandleForWriting
    // A process that exits before it reads its input must make the write fail with EPIPE, not end this process with SIGPIPE.
    _ = fcntl(input.fileDescriptor, F_SETNOSIGPIPE, 1)
    if let stdin {
      // A queue for this write alone: it blocks while git reads, and a global queue could hold it back until after the timeout.
      DispatchQueue(label: "git-atlas.process-stdin").async {
        try? input.write(contentsOf: Data(stdin.utf8))
        try? input.close()
      }
    } else {
      try? input.close()
    }
    if timeout > 0 {
      let item = DispatchWorkItem { [child] in child.expire() }
      lock.withLock { timer = item }
      processTimeouts.asyncAfter(deadline: .now() + timeout, execute: item)
    }
  }

  private func read(_ handle: FileHandle, isError: Bool) {
    handle.readabilityHandler = { [self] handle in
      let chunk = handle.availableData
      if chunk.isEmpty {
        handle.readabilityHandler = nil
        // Letting go of a pipe does not close it. Left open they add up, and past descriptor 10240 nothing can be launched.
        try? handle.close()
        oneDone()
      } else {
        append(chunk, isError: isError)
      }
    }
  }

  private func append(_ chunk: Data, isError: Bool) {
    let tooMuch = lock.withLock { () -> Bool in
      if isError { err.append(chunk) } else { out.append(chunk) }
      return out.count > limit
    }
    if tooMuch { child.stop() }
  }

  private func exited() {
    oneDone()
    guard let grace else { return }
    processTimeouts.asyncAfter(deadline: .now() + grace) { [self] in
      for reader in lock.withLock({ readers }) { reader.readabilityHandler = nil }
      deliver()
    }
  }

  private func oneDone() {
    let finished = lock.withLock { () -> Bool in
      remaining -= 1
      return remaining == 0
    }
    if finished { deliver() }
  }

  private func deliver() {
    guard lock.withLock({ resume != nil }) else { return }
    child.process.terminationHandler = nil
    let (stdout, stderr) = lock.withLock { (String(decoding: out, as: UTF8.self), String(decoding: err, as: UTF8.self)) }
    finish(.success((child.process.terminationStatus, stdout, stderr)))
  }

  private func finish(_ result: Result<(Int32, String, String), Error>) {
    let (done, pending) = lock.withLock { () -> (((Result<(Int32, String, String), Error>) -> Void)?, DispatchWorkItem?) in
      defer { resume = nil; timer = nil; readers = [] }
      return (resume, timer)
    }
    pending?.cancel()
    done?(result)
  }
}
