import Foundation

// "recovered/" and the words of the subject, with a number when that name is taken.
func recoveredName(subject: String, hash: String, taken: (String) -> Bool) -> String {
  var slug = ""
  for character in subject.lowercased() {
    if character.isASCII && (character.isLetter || character.isNumber) { slug.append(character) }
    else if !slug.hasSuffix("-") { slug.append("-") }
  }
  slug = String(slug.drop { $0 == "-" }.prefix(40))
  while slug.hasSuffix("-") { slug.removeLast() }
  let base = "recovered/\(slug.isEmpty ? shortHash(hash) : slug)"
  if !taken(base) { return base }
  var number = 2
  while taken("\(base)-\(number)") { number += 1 }
  return "\(base)-\(number)"
}

// Gives the commit a branch and nothing else: the checkout and the other branches stay as they are. Returns the name.
public func keepLost(_ git: GitRunner, hash: String, subject: String) async throws -> String {
  let branches = Set((await git.probe(["for-each-ref", "--format=%(refname:short)", "refs/heads"]) ?? "").components(separatedBy: "\n"))
  let name = recoveredName(subject: subject, hash: hash, taken: branches.contains)
  _ = try await git.run(["branch", "--no-track", name, hash])
  return name
}
