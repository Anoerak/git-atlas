import GitAtlasKit
import SwiftUI

// Lines of history that no branch reaches, newest first. A row opens to the message and the files, and a button keeps the line on a
// new branch.
struct LostFoundDialogView: View {
  let repo: RepoModel

  private var dialog: LostDialog { repo.lostDialog ?? LostDialog() }

  var body: some View {
    DialogFrame(title: String(localized: "Lost and Found"), subtitle: subtitle, note: dialog.status ?? String(localized: "Git forgets reflog entries after 30 to 90 days and removes unreachable commits when it cleans up. Changes that were never committed cannot be recovered."), noteIsError: dialog.failed) {
      list
    } buttons: {
      if dialog.searching { ProgressView().controlSize(.small) }
      Button(dialog.searchedAll ? "Searched" : dialog.searching ? "Searching…" : "Search Deeper") { repo.searchLostDeeper() }
        .disabled(dialog.searching || dialog.searchedAll || dialog.tips == nil)
        .help("Read every object of the repository. It takes longer, and finds what the reflogs forgot")
      Button("Close") { repo.closeLost() }.keyboardShortcut(.cancelAction)
    }
    .frame(width: 660, height: 520)
  }

  private var subtitle: String {
    dialog.searchedAll
      ? String(localized: "Every object of the repository was read, so this also has the commits of a deleted branch and a dropped stash.")
      : String(localized: "Commits that no branch, tag, remote branch or stash reaches any more, found in the reflogs. Keep one on a new branch: the branch you are on and your files stay as they are.")
  }

  @ViewBuilder
  private var list: some View {
    if let tips = dialog.tips {
      if tips.isEmpty {
        Text(dialog.searchedAll ? "Nothing is lost." : "Nothing is lost that the reflogs still remember. Search Deeper reads every object and can find more.")
          .font(Theme.base).foregroundStyle(Theme.muted).multilineTextAlignment(.center)
          .padding(.horizontal, 60).frame(maxWidth: .infinity, maxHeight: .infinity)
      } else {
        ScrollView {
          LazyVStack(spacing: 0) {
            ForEach(tips) { tip in
              LostRow(repo: repo, tip: tip)
              Divider().padding(.leading, 20)
            }
          }
        }
      }
    } else {
      ProgressView().controlSize(.small).frame(maxWidth: .infinity, maxHeight: .infinity)
    }
  }
}

private struct LostRow: View {
  let repo: RepoModel
  let tip: LostTip

  private var hash: String { tip.commit.hash }
  private var open: Bool { repo.lostDialog?.open.contains(hash) == true }

  private var facts: String {
    "\(tip.commit.author) · \(Format.age(tip.commit.time)) · \(Format.commits(tip.commits)) · \(shortHash(hash))"
  }

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack(spacing: 10) {
        Button { Task { await repo.toggleLost(hash) } } label: {
          HStack(spacing: 8) {
            Image(systemName: open ? "chevron.down" : "chevron.right").font(.system(size: 9, weight: .semibold)).frame(width: 12).foregroundStyle(Theme.muted)
            VStack(alignment: .leading, spacing: 2) {
              Text(tip.commit.subject.isEmpty ? String(localized: "No message") : tip.commit.subject).font(Theme.base).lineLimit(1)
              Text(facts).font(Theme.small).foregroundStyle(Theme.muted).lineLimit(1)
            }
            Spacer(minLength: 8)
          }
          .contentShape(Rectangle())
        }
        .buttonStyle(.plain).help(Format.absolute(tip.commit.time)).accessibilityValue(open ? "expanded" : "collapsed")
        Button { copyText(hash) } label: { Image(systemName: "doc.on.doc") }.buttonStyle(.borderless).help("Copy the hash").accessibilityLabel("Copy the hash")
        if let name = repo.lostDialog?.kept[hash] {
          Button("Kept") {}.disabled(true).help(name)
        } else {
          Button("Keep as Branch") { Task { await repo.keepFromDialog(tip.commit) } }
            .disabled(repo.lostDialog?.keeping.contains(hash) == true).help("Give this commit a new branch")
        }
      }
      .controlSize(.small)
      .padding(.horizontal, 20).padding(.vertical, 7)
      if open { LostDetailView(detail: repo.lostDialog?.details[hash]).padding(.leading, 40).padding(.trailing, 20).padding(.bottom, 10) }
    }
    .accessibilityElement(children: .contain)
  }
}

private struct LostDetailView: View {
  let detail: LostDetail?

  var body: some View {
    VStack(alignment: .leading, spacing: 4) {
      if let detail {
        Text(detail.message.isEmpty ? String(localized: "No message") : detail.message).font(Theme.base).textSelection(.enabled).padding(.bottom, 4)
        if detail.merge { Text("A merge commit: it lists no files.").font(Theme.small).foregroundStyle(Theme.muted) }
        ForEach(detail.files, id: \.path) { FileLine(file: $0) }
        if detail.more > 0 { Text("and \(detail.more) more files").font(Theme.small).foregroundStyle(Theme.muted) }
      } else {
        ProgressView().controlSize(.small)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
  }
}
