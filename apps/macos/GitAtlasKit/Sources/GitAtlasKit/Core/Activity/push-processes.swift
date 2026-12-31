import Foundation

// A `git push` found in the process list. The list has no working directory, so the caller looks that up.
public struct PushProcess: Equatable, Sendable, Hashable {
  public var pid: Int
  public var seconds: Int
  public var remote: String?
  public var branch: String?
  // From `git -C <path> push`; nil when the command did not say.
  public var directory: String?
}

// "1:02" or "01:02:03" or "2-03:04:05", as ps prints the elapsed time.
func parseElapsed(_ text: String) -> Int? {
  var days = 0
  var rest = Substring(text)
  if let dash = rest.firstIndex(of: "-") {
    guard let value = Int(rest[..<dash]) else { return nil }
    days = value
    rest = rest[rest.index(after: dash)...]
  }
  let parts = rest.split(separator: ":").map { Int($0) }
  guard !parts.isEmpty, !parts.contains(nil) else { return nil }
  return parts.compactMap { $0 }.reduce(0) { $0 * 60 + $1 } + days * 86400
}

// Reads `ps -axo pid=,etime=,command=`. Only the git program itself counts: its helpers (git-remote-https, ssh) have other names.
public func parsePushProcesses(_ output: String) -> [PushProcess] {
  output.split(separator: "\n").compactMap { line in
    let words = line.split(separator: " ", omittingEmptySubsequences: true).map(String.init)
    guard words.count >= 4, let pid = Int(words[0]), let seconds = parseElapsed(words[1]) else { return nil }
    let command = Array(words[2...])
    guard command[0].split(separator: "/").last == "git" else { return nil }
    var directory: String?
    var index = 1
    // Options before the subcommand: -C <path>, -c <key=value>, and flags.
    while index < command.count, command[index].hasPrefix("-") {
      if command[index] == "-C", index + 1 < command.count { directory = command[index + 1]; index += 1 }
      else if command[index] == "-c" { index += 1 }
      index += 1
    }
    guard index < command.count, command[index] == "push" else { return nil }
    let arguments = command[(index + 1)...].filter { !$0.hasPrefix("-") }
    let branch = arguments.dropFirst().first.map { $0.split(separator: ":").last.map(String.init) ?? $0 }
    return PushProcess(pid: pid, seconds: seconds, remote: arguments.first, branch: branch, directory: directory)
  }
}

public func pushActivity(_ process: PushProcess, repoName: String, repoPath: String?, branch: String?) -> Activity {
  let target = [process.branch ?? branch, process.remote.map { String(localized: "to \($0)", bundle: .module) }].compactMap { $0 }.joined(separator: " ")
  return Activity(
    id: "push:\(repoPath ?? String(process.pid))", kind: .push, repoName: repoName, repoPath: repoPath,
    title: String(localized: "Pushing", bundle: .module), subtitle: target, symbol: "arrow.up", count: nil, tint: .info, urgency: 40, lasts: nil,
    body: .push(PushBody(branch: process.branch ?? branch, remote: process.remote, seconds: process.seconds)))
}
