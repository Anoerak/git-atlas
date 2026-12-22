import Foundation

// What the machine is running, read with the system's own tools. No shell: the arguments are fixed.
enum ProcessList {
  nonisolated static func read() async -> String { await run("/bin/ps", ["-axo", "pid=,etime=,command="]) }

  // The folder a process runs in, for a push started without `-C`.
  nonisolated static func directory(of pid: Int) async -> String? {
    let out = await run("/usr/sbin/lsof", ["-a", "-d", "cwd", "-p", String(pid), "-Fn"])
    return out.split(separator: "\n").first { $0.hasPrefix("n/") }.map { String($0.dropFirst()) }
  }

  private nonisolated static func run(_ path: String, _ arguments: [String]) async -> String {
    await withCheckedContinuation { continuation in
      DispatchQueue.global(qos: .utility).async {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: path)
        process.arguments = arguments
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = FileHandle.nullDevice
        do { try process.run() } catch {
          continuation.resume(returning: "")
          return
        }
        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        continuation.resume(returning: String(decoding: data, as: UTF8.self))
      }
    }
  }
}
