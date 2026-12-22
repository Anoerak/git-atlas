import Foundation

private let heads = "refs/heads/"
private let remotes = "refs/remotes/"
private let tags = "refs/tags/"

let refsFormat = ["%(refname)", "%(objectname)", "%(*objectname)", "%(upstream)", "%(HEAD)", "%(upstream:track)"].joined(separator: "%1f")

// `%(upstream:track)`: "[ahead 2, behind 1]", "[gone]", or empty when in step.
func parseTrack(_ track: String) -> (ahead: Int, behind: Int) {
  (Int(track.firstMatch(of: /ahead (\d+)/)?.1 ?? "") ?? 0, Int(track.firstMatch(of: /behind (\d+)/)?.1 ?? "") ?? 0)
}

// The longest remote name wins, so "up/stream" beats "up".
func splitRemote(_ rest: String, remoteNames: [String]) -> (remote: String, branch: String)? {
  let match = remoteNames.filter { rest.hasPrefix("\($0)/") }.max { $0.count < $1.count }
  return match.map { ($0, String(rest.dropFirst($0.count + 1))) }
}

private func stripRemotePrefix(_ upstream: String) -> String? {
  upstream.hasPrefix(remotes) ? String(upstream.dropFirst(remotes.count)) : nil
}

func parseRefs(_ output: String, remoteNames: [String]) -> [RefRecord] {
  var refs: [RefRecord] = []
  for line in output.components(separatedBy: "\n") {
    let f = line.components(separatedBy: fieldSeparator)
    func field(_ i: Int) -> String { i < f.count ? f[i] : "" }
    let fullName = field(0)
    guard !fullName.isEmpty, !field(1).isEmpty else { continue }
    let hash = field(2).isEmpty ? field(1) : field(2)
    if fullName.hasPrefix(heads) {
      let counts = parseTrack(field(5))
      refs.append(RefRecord(fullName: fullName, name: String(fullName.dropFirst(heads.count)), kind: .branch, hash: hash, current: field(4) == "*", upstream: stripRemotePrefix(field(3)), ahead: counts.ahead, behind: counts.behind, merged: false, remote: nil))
    } else if fullName.hasPrefix(remotes) {
      let name = String(fullName.dropFirst(remotes.count))
      guard let parts = splitRemote(name, remoteNames: remoteNames), parts.branch != "HEAD" else { continue }
      refs.append(RefRecord(fullName: fullName, name: name, kind: .remote, hash: hash, current: false, upstream: nil, ahead: 0, behind: 0, merged: false, remote: parts.remote))
    } else if fullName.hasPrefix(tags) {
      refs.append(RefRecord(fullName: fullName, name: String(fullName.dropFirst(tags.count)), kind: .tag, hash: hash, current: false, upstream: nil, ahead: 0, behind: 0, merged: false, remote: nil))
    }
  }
  return refs
}
