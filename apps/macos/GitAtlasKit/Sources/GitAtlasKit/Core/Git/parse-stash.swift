import Foundation

let stashFormat = ["%H", "%P", "%gd", "%gs", "%ct"].joined(separator: "%x1f")

func parseStashes(_ output: String) -> [StashRecord] {
  output.components(separatedBy: "\n").compactMap { line in
    let f = line.components(separatedBy: fieldSeparator)
    func field(_ i: Int) -> String { i < f.count ? f[i] : "" }
    guard !field(0).isEmpty, !field(2).isEmpty, let base = field(1).components(separatedBy: " ").first, !base.isEmpty else { return nil }
    return StashRecord(ref: field(2), hash: field(0), base: base, message: field(3), time: Int(field(4)) ?? 0)
  }
}
