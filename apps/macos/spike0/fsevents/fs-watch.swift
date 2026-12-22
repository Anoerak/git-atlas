// Spike 0, item 4: FSEvents on a repository. Prints "epoch_seconds flags path" per event, latency in seconds as argument 2.
// Run: swiftc fs-watch.swift -o fs-watch && ./fs-watch /path/to/repo 0.05
import Foundation
import CoreServices

setvbuf(stdout, nil, _IOLBF, 0)
let root = CommandLine.arguments[1]
let latency = Double(CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : "0.05") ?? 0.05
let callback: FSEventStreamCallback = { _, _, count, paths, flags, _ in
  let list = unsafeBitCast(paths, to: NSArray.self) as! [String]
  let now = Date().timeIntervalSince1970
  for i in 0..<count { print(String(format: "%.4f %x %@", now, flags[i], list[i])) }
}
let flags = UInt32(kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagUseCFTypes)
guard let stream = FSEventStreamCreate(nil, callback, nil, [root] as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), latency, flags) else { exit(1) }
FSEventStreamSetDispatchQueue(stream, DispatchQueue.main)
FSEventStreamStart(stream)
print("watching", root, "latency", latency)
RunLoop.main.run()
