import GitAtlasKit
import SwiftUI

// The hover card of a branch in the side panel: the last commit, where it stands against its upstream and against the main branch,
// a trial merge, the working tree for the current branch, and the commits of the last two weeks.
struct BranchCardView: View {
  let repo: RepoModel
  let name: String
  @State private var card: BranchCard?
  @State private var failed = false

  var body: some View {
    Group {
      if let card { content(card) } else {
        Text(failed ? "Could not read this branch." : "Reading the branch…").foregroundStyle(Theme.secondary).padding(16)
      }
    }
    .frame(width: 340).fixedSize(horizontal: false, vertical: true)
    .task(id: name) {
      card = nil
      failed = false
      do { card = try await readBranchCard(repo.git, name: name) } catch { failed = true }
    }
  }

  private func content(_ card: BranchCard) -> some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack(spacing: 6) {
        Image(systemName: card.isRemote ? "cloud" : "arrow.triangle.branch").foregroundStyle(Theme.secondary)
        Text(card.name).font(.system(size: 13, weight: .semibold)).lineLimit(1).truncationMode(.middle)
        if card.current { Text("current").font(.system(size: 10.5, weight: .semibold)).padding(.horizontal, 6).padding(.vertical, 1).background(Theme.chip, in: Capsule()) }
      }
      Text(kind(card)).font(.system(size: 12)).foregroundStyle(Theme.secondary)
      Divider()
      row("Last commit") {
        Text(card.subject).font(.system(size: 12.5)).fixedSize(horizontal: false, vertical: true)
        Text("\(card.author) · \(Format.age(card.time)) · \(shortHash(card.hash))").font(.system(size: 11.5)).foregroundStyle(Theme.secondary)
      }
      if let base = card.base, let started = card.startedTime, let ahead = card.baseAhead, ahead > 0 {
        row("Started") { Text(ahead == 1 ? "\(Format.ago(started)), \(ahead) commit after it left \(base)" : "\(Format.ago(started)), \(ahead) commits after it left \(base)").font(.system(size: 12.5)) }
      }
      if let upstream = card.upstream { row("Upstream") { upstreamText(upstream) } }
      if let base = card.base, let ahead = card.baseAhead, let behind = card.baseBehind {
        row("Against \(base)") { counts(ahead: ahead, behind: behind, tail: "\(base)") }
      }
      if let merge = mergeRow(card) { merge }
      if let local = card.local { row("Working tree") { Text(localText(local)).font(.system(size: 12.5)) } }
      row("Last 14 days") {
        Bars(counts: card.activity)
        Text(card.activityTotal == 0 ? "No commits" : "\(card.activityTotal) \(card.activityTotal == 1 ? "commit" : "commits")").font(.system(size: 11.5)).foregroundStyle(Theme.secondary)
      }
    }
    .padding(14)
  }

  private func kind(_ card: BranchCard) -> String {
    if card.isRemote { return "Remote branch, as last fetched" }
    if let upstream = card.upstream { return "Local branch · tracks \(upstream.name)" }
    return "Local branch · not pushed"
  }

  private func counts(ahead: Int, behind: Int, tail: String) -> some View {
    HStack(spacing: 4) {
      Text("↑\(ahead)").foregroundStyle(Theme.passing)
      Text("ahead").foregroundStyle(Theme.secondary)
      Text("↓\(behind)").foregroundStyle(Theme.running)
      Text("behind \(tail)").foregroundStyle(Theme.secondary)
    }
    .font(.system(size: 12.5))
  }

  private func mergeRow(_ card: BranchCard) -> AnyView? {
    guard let base = card.base, card.merge != .itself, card.merge != .unknown else { return nil }
    let note = "git merge-tree, nothing is changed"
    switch card.merge {
    case .merged: return AnyView(row("Merge check") { Text("Already merged into \(base)").font(.system(size: 12.5)) })
    case .clean:
      return AnyView(row("Merge check") {
        Text("Merges cleanly into \(base)").font(.system(size: 12.5))
        Text(note).font(.system(size: 11.5)).foregroundStyle(Theme.muted)
      })
    default:
      let first = card.conflicts.first ?? ""
      let count = card.conflicts.count
      return AnyView(row("Merge check") {
        Label(count == 1 ? "\(count) conflict in \(first)" : "\(count) conflicts in \(first) and \(count - 1) more", systemImage: "exclamationmark.triangle.fill")
          .font(.system(size: 12.5)).foregroundStyle(Theme.running)
        Text(note).font(.system(size: 11.5)).foregroundStyle(Theme.muted)
      })
    }
  }

  @ViewBuilder private func upstreamText(_ upstream: BranchTrack) -> some View {
    if upstream.gone {
      Text("\(upstream.name) no longer exists on the remote").font(.system(size: 12.5))
    } else if upstream.ahead == 0 && upstream.behind == 0 {
      Text("In step with \(upstream.name)").font(.system(size: 12.5))
    } else {
      counts(ahead: upstream.ahead, behind: upstream.behind, tail: upstream.name)
    }
  }

  private func localText(_ local: LocalState) -> String {
    let parts = [local.staged > 0 ? "\(local.staged) staged" : "", local.changed > 0 ? "\(local.changed) changed" : "",
                 local.untracked > 0 ? "\(local.untracked) untracked" : "", local.stashes > 0 ? "\(local.stashes) \(local.stashes == 1 ? "stash" : "stashes")" : ""]
    let text = parts.filter { !$0.isEmpty }.joined(separator: " · ")
    return text.isEmpty ? "Clean" : text
  }

  private func row<Content: View>(_ key: String, @ViewBuilder _ content: () -> Content) -> some View {
    VStack(alignment: .leading, spacing: 2) {
      Text(key).font(.system(size: 10.5, weight: .semibold)).tracking(0.5).textCase(.uppercase).foregroundStyle(Theme.muted)
      content()
    }
  }
}

// One bar per two days, oldest first; a day without commits is a stub.
private struct Bars: View {
  let counts: [Int]

  var body: some View {
    HStack(alignment: .bottom, spacing: 3) {
      ForEach(Array(counts.enumerated()), id: \.offset) { _, count in
        RoundedRectangle(cornerRadius: 1.5)
          .fill(count > 0 ? Theme.accent : Theme.chip)
          .frame(width: 10, height: count > 0 ? CGFloat(min(4 + count * 3, 26)) : 2)
      }
    }
    .frame(height: 26, alignment: .bottom)
  }
}
