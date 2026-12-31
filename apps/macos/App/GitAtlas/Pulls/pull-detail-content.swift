import AppKit
import GitAtlasKit
import SwiftUI

// One pull request in an inspector: the search result at once, then what GitHub says about it (files, reviewers, each check).
// The pull requests table and the inbox both show it; the inbox adds its own buttons.
struct PullDetailContent<Actions: View>: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel
  let repo: String
  let number: Int
  let fallback: PullRequest?
  var reason: String?
  var title: String?
  // Replaces the plain opening of the page, so the inbox can mark the thread read as well.
  var open: (() -> Void)?
  // Set where a panel can show a file's diff: a click on a file of the pull request opens it there.
  var opensFiles = false
  @ViewBuilder var actions: () -> Actions

  private var detail: PullRequestDetail? { github.detail(repo: repo, number: number) }
  private var url: String? { detail?.url ?? fallback?.url }

  var body: some View {
    ScrollView {
      VStack(alignment: .leading, spacing: 10) {
        header
        if let reason { Row(label: String(localized: "Reason"), text: reason, color: Theme.text) }
        if let branch { Row(label: String(localized: "Branch"), text: branch, color: Theme.text, mono: true) }
        review
        if let detail { Row(label: String(localized: "Changes"), text: "\(Format.files(detail.changedFiles)) +\(detail.additions) −\(detail.deletions)", color: Theme.text) }
        checks
        files
        if let failure = github.detailErrors["\(repo)#\(number)"] { Text(failure).foregroundStyle(Theme.failing) }
      }
      .padding(14).frame(maxWidth: .infinity, alignment: .leading)
    }
    .scrollEdgeEffectStyle(.hard, for: .bottom)
    .safeAreaBar(edge: .bottom, spacing: 0) {
      GlassEffectContainer(spacing: 8) {
        HStack(spacing: 8) {
          if let url, let link = URL(string: url) {
            Button { if let open { open() } else { NSWorkspace.shared.open(link) } } label: { Label("Open on GitHub", systemImage: "arrow.up.right.square") }.buttonStyle(.glassProminent).tint(Theme.accent)
          }
          actions()
          if let path = github.localRepos[repo.lowercased()] {
            Button { app.show(repoAt: path) } label: { Label("Show in Graph", systemImage: "arrow.triangle.branch") }.buttonStyle(.glass)
          }
          if let url {
            Button { NSPasteboard.general.clearContents(); NSPasteboard.general.setString(url, forType: .string) } label: { Image(systemName: "doc.on.doc") }.buttonStyle(.glass).help("Copy the link").accessibilityLabel("Copy the link")
          }
        }
        .controlSize(.regular).frame(maxWidth: .infinity, alignment: .leading).padding(12)
      }
    }
  }

  private var header: some View {
    VStack(alignment: .leading, spacing: 6) {
      HStack(alignment: .firstTextBaseline, spacing: 6) {
        if let detail { DetailStateIcon(detail: detail) } else if let fallback { StateIcon(state: prState(fallback)) }
        Text(detail?.title ?? fallback?.title ?? title ?? "\(repo) #\(number)").font(.system(size: 14, weight: .semibold)).foregroundStyle(Theme.strong).lineSpacing(2)
      }
      let author = detail?.author ?? fallback?.author
      let created = detail?.createdAt ?? fallback?.createdAt
      Text("\(repo.split(separator: "/").last.map(String.init) ?? repo) #\(number)" + (author.map { " " + String(localized: "by \($0)") } ?? "") + (created.map { String(localized: ", opened \(Self.ago($0))") } ?? ""))
        .foregroundStyle(Theme.dim)
    }
  }

  private static func ago(_ timestamp: String) -> String {
    guard let date = parseTimestamp(timestamp) else { return "" }
    return Format.ago(Int(date.timeIntervalSince1970))
  }

  private var branch: String? {
    if let detail, !detail.branch.isEmpty { return "\(detail.branch) → \(detail.base)" }
    return fallback.flatMap { $0.branch.isEmpty ? nil : $0.branch }
  }

  @ViewBuilder private var review: some View {
    if let detail {
      switch detail.state {
      case .merged: Row(label: String(localized: "State"), text: String(localized: "Merged"), color: Theme.merged)
      case .closed: Row(label: String(localized: "State"), text: String(localized: "Closed without merging"), color: Theme.failing)
      case .open:
        if !detail.requestedReviewers.isEmpty {
          Row(label: String(localized: "Review"), text: String(localized: "Waiting for \(detail.requestedReviewers.joined(separator: ", "))"), color: Theme.running)
        } else {
          Row(label: String(localized: "Review"), text: detail.isDraft ? String(localized: "Draft") : reviewText(detail.reviewDecision).prefix(1).uppercased() + reviewText(detail.reviewDecision).dropFirst(), color: detail.reviewDecision == .approved ? Theme.passing : Theme.text)
        }
      }
    } else if let fallback {
      Row(label: String(localized: "Review"), text: prState(fallback).text, color: prState(fallback).tint)
    }
  }

  @ViewBuilder private var files: some View {
    if let detail, !detail.files.isEmpty {
      HStack {
        Text("Files changed").font(.system(size: 11, weight: .semibold)).tracking(0.55).textCase(.uppercase).foregroundStyle(Theme.muted)
        Spacer()
        FileViewTools(lists: [ScopedFiles(scope: "pull", files: detail.files)])
      }
      .padding(.top, 6)
      VStack(spacing: 0) {
        FileTreeList(files: detail.files, scope: "pull", inset: 0, onOpen: opensFiles ? { file in Task { await github.openPullFile(file.path, repo: repo, number: number, on: app.pages) } } : nil) { file, depth in InspectorFileRow(
            file: file, depth: depth, open: opensFiles ? { file in Task { await github.openPullFile(file.path, repo: repo, number: number, on: app.pages) } } : nil,
            isOpen: opensFiles && app.pages.openPullFile == file.path) }
      }
      // Only the first pages are read for a very large pull request.
      if detail.files.count < detail.changedFiles {
        Text("Showing \(detail.files.count) of \(detail.changedFiles) files").font(Theme.small).foregroundStyle(Theme.muted)
      }
    }
  }

  @ViewBuilder private var checks: some View {
    if let detail, !detail.checks.isEmpty {
      let failed = detail.checks.filter { $0.status == .failed }.count
      let pending = detail.checks.filter { $0.status == .running || $0.status == .queued }.count
      let passed = detail.checks.count - failed - pending
      HStack(spacing: 8) {
        Text("Checks").font(.system(size: 11, weight: .semibold)).tracking(0.55).textCase(.uppercase).foregroundStyle(Theme.muted)
        if failed > 0 { Text("\(failed) of \(detail.checks.count) failed").foregroundStyle(Theme.failing) }
        else if pending > 0 { Text("\(pending) of \(detail.checks.count) running").foregroundStyle(Theme.running) }
        else { Text("\(passed) of \(detail.checks.count) passed").foregroundStyle(Theme.passing) }
      }
      .padding(.top, 6)
      VStack(spacing: 0) {
        ForEach(detail.checks) { check in
          HStack(spacing: 8) {
            CheckStatusIcon(status: check.status).frame(width: 18)
            Text(check.name).lineLimit(1)
            Spacer(minLength: 8)
            Text(check.status == .queued ? String(localized: "queued") : (check.duration(now: AppClock.now) ?? "")).foregroundStyle(Theme.faint).font(Theme.small)
          }
          .frame(height: 26)
        }
      }
    } else if detail != nil {
      Text("No checks").foregroundStyle(Theme.muted).padding(.top, 6)
    } else if github.detailErrors["\(repo)#\(number)"] == nil {
      HStack(spacing: 8) { ProgressView().controlSize(.small); Text("Reading the pull request…").foregroundStyle(Theme.muted) }.padding(.top, 6)
    }
  }
}

private struct Row: View {
  let label: String
  let text: String
  let color: Color
  var mono = false

  var body: some View {
    HStack(alignment: .firstTextBaseline, spacing: 8) {
      Text(label).foregroundStyle(Theme.muted).frame(width: 64, alignment: .leading)
      Text(text).font(mono ? Theme.mono : Theme.base).foregroundStyle(color)
    }
  }
}
