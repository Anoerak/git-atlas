import GitAtlasKit
import SwiftUI
import UniformTypeIdentifiers

// A local branch label dragged onto a commit moves the branch there (after the dialog shows what changes). The label travels as plain
// text with a prefix, so a drop of anything else is ignored and no type has to be declared in the app's Info.plist.
enum BranchDrag {
  private nonisolated static let prefix = "git-atlas-branch:"

  nonisolated static func payload(_ branch: String) -> String { prefix + branch }

  nonisolated static func branch(in text: String) -> String? {
    text.hasPrefix(prefix) ? String(text.dropFirst(prefix.count)) : nil
  }

  static func canDrag(_ badge: RefBadge) -> Bool { badge.kind == .head || badge.kind == .local }
}

// The branch being dragged and the commit it sits on, kept while the pointer is over the graph so a row can say what a drop would do. A drag
// that is cancelled does not announce itself, so an old one stops counting after a minute.
struct BranchDragState {
  var branch: String
  var tip: String
  var started = Date()
}

extension View {
  // Only local branch labels (and the checked-out one) can be picked up.
  @ViewBuilder func branchDraggable(_ badge: RefBadge, tip: String, repo: RepoModel) -> some View {
    if BranchDrag.canDrag(badge) {
      onDrag {
        repo.branchDrag = BranchDragState(branch: badge.label, tip: tip)
        return NSItemProvider(object: BranchDrag.payload(badge.label) as NSString)
      }
    } else {
      self
    }
  }
}

extension RepoModel {
  var activeBranchDrag: BranchDragState? {
    branchDrag.flatMap { Date().timeIntervalSince($0.started) < 60 ? $0 : nil }
  }

  // What dropping the dragged branch on this commit would do, in the extension's words; nil on its own commit.
  func branchDragHint(over hash: String) -> DragHint? {
    guard let drag = activeBranchDrag, let rows = graph?.rows else { return nil }
    return dragHint(branch: drag.branch, relation: relate(rows, tip: drag.tip, target: hash))
  }
}

// One row as a drop target. Nothing happens on the branch's own commit or on the uncommitted-changes row.
struct BranchDropDelegate: DropDelegate {
  let repo: RepoModel
  let row: GraphRow
  @Binding var target: String?

  private var canDrop: Bool {
    guard row.hash != wipHash else { return false }
    if let drag = repo.activeBranchDrag { return drag.tip != row.hash }
    return true
  }

  func validateDrop(info: DropInfo) -> Bool { canDrop && info.hasItemsConforming(to: [.text]) }

  func dropEntered(info: DropInfo) {
    if canDrop { target = row.hash }
  }

  func dropExited(info: DropInfo) {
    if target == row.hash { target = nil }
  }

  func dropUpdated(info: DropInfo) -> DropProposal? { DropProposal(operation: canDrop ? .move : .forbidden) }

  func performDrop(info: DropInfo) -> Bool {
    target = nil
    guard canDrop, let provider = info.itemProviders(for: [.text]).first else { return false }
    let repo = repo
    let hash = row.hash
    _ = provider.loadObject(ofClass: NSString.self) { object, _ in
      guard let text = object as? String, let branch = BranchDrag.branch(in: text) else { return }
      Task { @MainActor in
        repo.branchDrag = nil
        if !repo.branchTips(at: hash).contains(branch) { await repo.openMove(branch: branch, hash: hash) }
      }
    }
    return true
  }
}

// The hint under the pointer: what the drop would do, on the row it would land on.
struct DragHintChip: View {
  let hint: DragHint

  var body: some View {
    HStack(spacing: 6) {
      Text(hint.title).fontWeight(.semibold)
      Text(hint.text).foregroundStyle(Theme.secondary)
    }
    .font(Theme.small)
    .padding(.horizontal, 10).padding(.vertical, 3)
    .background(.regularMaterial, in: Capsule())
    .overlay(Capsule().strokeBorder(Theme.accent.opacity(0.5), lineWidth: 1))
    .padding(.trailing, 14)
    .allowsHitTesting(false)
    .accessibilityHidden(true)
  }
}
