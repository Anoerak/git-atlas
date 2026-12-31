import GitAtlasKit
import SwiftUI

// The hover card of a commit: who and when, the message, its parents, the biggest files, and the branches and tags that reach it.
struct CommitCardView: View {
  let repo: RepoModel
  let hash: String
  let avatar: String
  @State private var card: CommitCard?
  @State private var failed = false
  private static let maxFiles = 4

  var body: some View {
    Group {
      if let card { content(card) } else {
        Text(failed ? "Could not read this commit." : "Reading the commit…").foregroundStyle(Theme.secondary).padding(16)
      }
    }
    .frame(width: 360).fixedSize(horizontal: false, vertical: true)
    .task(id: hash) {
      card = nil
      failed = false
      do { card = try await readCommitCard(repo.git, hash: hash) } catch { failed = true }
    }
  }

  private func content(_ card: CommitCard) -> some View {
    let detail = card.view.detail
    return VStack(alignment: .leading, spacing: 10) {
      HStack(spacing: 8) {
        CommitAvatar(name: detail.authorName, key: avatar, size: 24)
        Text(detail.authorName).font(.system(size: 13, weight: .semibold)).lineLimit(1)
        Spacer(minLength: 8)
        Text(Format.age(detail.authorTime)).font(.system(size: 12)).foregroundStyle(Theme.secondary)
      }
      VStack(alignment: .leading, spacing: 3) {
        Text(detail.subject).font(.system(size: 13, weight: .semibold)).fixedSize(horizontal: false, vertical: true)
        if let line = detail.body.trimmingCharacters(in: .whitespacesAndNewlines).split(separator: "\n").first {
          Text(line).font(.system(size: 12)).foregroundStyle(Theme.secondary).lineLimit(2)
        }
      }
      HStack(spacing: 6) {
        Text(shortHash(detail.hash)).font(.system(size: 11.5, design: .monospaced))
        Text("·").foregroundStyle(Theme.muted)
        Text(parents(detail.parents))
          .font(.system(size: 11.5, design: .monospaced)).foregroundStyle(Theme.secondary).lineLimit(1)
      }
      Text(Format.absolute(detail.authorTime)).font(.system(size: 11)).foregroundStyle(Theme.muted)
      if !card.view.files.isEmpty { files(card.view.files) }
      refs(card.refs)
    }
    .padding(14)
  }

  private func parents(_ hashes: [String]) -> String {
    let list = hashes.map(shortHash).joined(separator: " · ").nonEmpty ?? String(localized: "parent.none", defaultValue: "none")
    return hashes.count > 1 ? String(localized: "parents \(list)") : String(localized: "parent \(list)")
  }

  private func files(_ all: [FileChange]) -> some View {
    let size = { (file: FileChange) in (file.additions ?? 0) + (file.deletions ?? 0) }
    let sorted = all.sorted { size($0) > size($1) }
    let added = all.reduce(0) { $0 + ($1.additions ?? 0) }
    let removed = all.reduce(0) { $0 + ($1.deletions ?? 0) }
    return VStack(alignment: .leading, spacing: 4) {
      Divider()
      HStack {
        Text("Files").font(.system(size: 11, weight: .semibold)).textCase(.uppercase).foregroundStyle(Theme.muted)
        Spacer()
        Text("\(all.count) · +\(added) −\(removed)").font(.system(size: 11.5, design: .monospaced)).foregroundStyle(Theme.secondary)
      }
      ForEach(sorted.prefix(Self.maxFiles), id: \.path) { file in
        HStack(spacing: 6) {
          Text(file.status.rawValue).font(.system(size: 11, weight: .semibold, design: .monospaced)).foregroundStyle(file.status.tint).frame(width: 12)
          Text(file.path.split(separator: "/").last.map(String.init) ?? file.path).font(.system(size: 12)).lineLimit(1)
          Text(file.path.contains("/") ? String(file.path[..<file.path.lastIndex(of: "/")!]) : "").font(.system(size: 11)).foregroundStyle(Theme.muted).lineLimit(1).truncationMode(.head)
          Spacer(minLength: 4)
          if let n = file.additions, n > 0 { Text("+\(n)").font(.system(size: 11, design: .monospaced)).foregroundStyle(Theme.added) }
          if let n = file.deletions, n > 0 { Text("−\(n)").font(.system(size: 11, design: .monospaced)).foregroundStyle(Theme.removed) }
        }
      }
      if all.count > Self.maxFiles { Text("and \(all.count - Self.maxFiles) more").font(.system(size: 11)).foregroundStyle(Theme.muted) }
    }
  }

  private func refs(_ refs: ContainingRefs) -> some View {
    let names = refs.branches.map { ($0, false) } + refs.remotes.map { ($0, true) }
    return VStack(alignment: .leading, spacing: 6) {
      Divider()
      Text(Format.branches(names.count))
        .font(.system(size: 11, weight: .semibold)).textCase(.uppercase).foregroundStyle(Theme.muted)
      FlowLayout(spacing: 4) {
        ForEach(Array(names.prefix(8).enumerated()), id: \.offset) { _, entry in
          Label(entry.0, systemImage: entry.1 ? "cloud" : "arrow.triangle.branch").font(.system(size: 11)).lineLimit(1)
            .padding(.horizontal, 6).padding(.vertical, 2).background(Theme.ink(0.08), in: Capsule())
        }
        if names.count > 8 { Text("+\(names.count - 8)").font(.system(size: 11)).foregroundStyle(Theme.muted) }
      }
      Text(refs.tags.first.map { "First in \($0)" } ?? "Not in any tag yet").font(.system(size: 11.5)).foregroundStyle(refs.tags.isEmpty ? Theme.muted : Theme.tag)
    }
  }
}

private extension String {
  var nonEmpty: String? { isEmpty ? nil : self }
}
