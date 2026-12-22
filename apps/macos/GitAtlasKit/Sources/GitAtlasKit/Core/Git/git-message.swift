import Foundation

// Colour and cursor sequences, and window titles: hooks print them even when nothing is watching.
private let ansi = try! NSRegularExpression(pattern: "\u{1b}(?:\\[[0-?]*[ -/]*[@-~]|\\][^\u{07}\u{1b}]*(?:\u{07}|\u{1b}\\\\)|[@-_])")
private let tailLines = 6
private let longOutput = 10

private func isNoise(_ line: String) -> Bool {
  ["hint: ", "remote: ", "warning: ", "From ", "To "].contains { line.hasPrefix($0) }
}

private func isReason(_ line: String) -> Bool { line.hasPrefix("fatal: ") || line.hasPrefix("error: ") }

// A line with a letter or a digit says something; a box border or a rule does not.
private func saysSomething(_ line: String) -> Bool { line.contains { $0.isLetter || $0.isNumber } }

private func trimEnd(_ text: String) -> String {
  String(text.reversed().drop { $0.isWhitespace }.reversed())
}

// What a person would have seen in a terminal: no escape codes, and only the last version of a line that was redrawn.
func cleanOutput(_ text: String) -> String {
  let stripped = ansi.stringByReplacingMatches(in: text, range: NSRange(text.startIndex..., in: text), withTemplate: "")
  return stripped.replacingOccurrences(of: "\r\n", with: "\n")
    .components(separatedBy: "\n")
    .map { trimEnd($0.components(separatedBy: "\r").last { !$0.isEmpty } ?? "") }
    .joined(separator: "\n")
    .trimmingCharacters(in: .whitespacesAndNewlines)
}

// The line that says what went wrong. Git prints fetch output and hints around it, and puts it last.
// A hook that fails prints its own report with no "error:" line, often framed in a box and long: the end of the output says why.
func gitMessage(_ raw: String) -> String {
  let lines = cleanOutput(raw).components(separatedBy: "\n")
  let reason = lines.firstIndex(where: isReason)
  let said = lines.filter(saysSomething)
  let first = lines.first { !$0.trimmingCharacters(in: .whitespaces).isEmpty && !isNoise($0) } ?? ""
  let framed = !first.isEmpty && !saysSomething(first)
  if reason == nil, !said.isEmpty, framed || said.count > longOutput {
    return said.suffix(tailLines).map { $0.trimmingCharacters(in: .whitespaces) }.joined(separator: "\n")
  }
  let start = reason ?? max(0, lines.firstIndex { !$0.trimmingCharacters(in: .whitespaces).isEmpty && !isNoise($0) } ?? 0)
  let head = lines[start]
  guard head.hasSuffix(":") else { return head }
  var items: [String] = []
  for line in lines[(start + 1)...] {
    guard let c = line.first, c.isWhitespace, !line.trimmingCharacters(in: .whitespaces).isEmpty else { break }
    items.append(line.trimmingCharacters(in: .whitespaces))
  }
  return items.isEmpty ? head : "\(head) \(items.joined(separator: " "))"
}
