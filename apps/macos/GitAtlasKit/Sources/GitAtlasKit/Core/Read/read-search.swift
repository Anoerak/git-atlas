import Foundation

private let minPrefix = 4
private let maxCandidates = 50
private let hexDigits = CharacterSet(charactersIn: "0123456789abcdef")

private func countCommits(_ git: GitRunner, _ query: SearchQuery) async -> Int {
  Int((await git.probe(["rev-list", "--count"] + revisionArgs(query.scope) + ["--"]))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? "") ?? 0
}

// The files and lines that made each commit match; message and author searches need no second pass.
private func readMatches(_ git: GitRunner, _ query: SearchQuery, _ commits: [CommitWithBody]) async -> [String: [SearchMatch]] {
  guard query.mode == .content || query.mode == .file, !commits.isEmpty else { return [:] }
  let output = await git.probe(buildMatchArgs(query, hashes: commits.map(\.record.hash))) ?? ""
  return query.mode == .file ? parseNameMatches(output) : parsePatchMatches(output, test: lineTest(query))
}

private func reachable(_ git: GitRunner, _ hash: String) async -> Bool {
  let refs = await git.probe(["for-each-ref", "--count=1", "--contains=\(hash)", "--format=%(refname)", "refs/heads", "refs/remotes", "refs/tags"])
  if !(refs?.trimmingCharacters(in: .whitespacesAndNewlines) ?? "").isEmpty { return true }
  return await git.probe(["merge-base", "--is-ancestor", hash, "HEAD"]) != nil
}

// Commits whose hash starts with `prefix`, found through the object database instead of walking history.
func findByHashPrefix(_ git: GitRunner, _ prefix: String) async -> [CommitWithBody] {
  let text = prefix.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
  guard text.count >= minPrefix, text.unicodeScalars.allSatisfy({ hexDigits.contains($0) }) else { return [] }
  let objects = (await git.probe(["rev-parse", "--disambiguate=\(text)"]))?.components(separatedBy: "\n").filter { !$0.isEmpty }.prefix(maxCandidates) ?? []
  if objects.isEmpty { return [] }
  guard let types = try? await git.run(["cat-file", "--batch-check=%(objectname) %(objecttype)"], stdin: objects.joined(separator: "\n") + "\n") else { return [] }
  let hashes = types.components(separatedBy: "\n").filter { $0.hasSuffix(" commit") }.compactMap { $0.components(separatedBy: " ").first }
  guard !hashes.isEmpty, let found = try? await git.run(["log", "--no-walk=unsorted", "-z", "--no-color", "--format=\(bodyFormat)"] + hashes + ["--"]) else { return [] }
  var kept: [CommitWithBody] = []
  for commit in parseLogWithBody(found) where await reachable(git, commit.record.hash) { kept.append(commit) }
  return kept
}

private func findCommits(_ git: GitRunner, _ query: SearchQuery) async throws -> (commits: [CommitWithBody], truncated: Bool) {
  if query.mode == .hash { return (await findByHashPrefix(git, query.text), false) }
  let all = parseLogWithBody(try await git.run(buildSearchArgs(query, limit: searchLimit)))
  return (Array(all.prefix(searchLimit)), all.count > searchLimit)
}

// The whole history, not only what the graph has loaded. An invalid regular expression is the usual error; git says so on its first line.
public func readSearch(_ git: GitRunner, query: SearchQuery) async -> SearchResult {
  if query.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { return SearchResult() }
  do {
    async let scanned = countCommits(git, query)
    let (commits, truncated) = try await findCommits(git, query)
    let found = await readMatches(git, query, commits)
    let hits = commits.map { toHit($0, query, found[$0.record.hash] ?? []) }
    return SearchResult(hits: hits, scanned: await scanned, truncated: truncated)
  } catch let error as GitError {
    let first = error.message.components(separatedBy: "\n").first ?? error.message
    return SearchResult(error: first.hasPrefix("fatal: ") ? String(first.dropFirst(7)) : first)
  } catch {
    return SearchResult(error: "\(error)")
  }
}
