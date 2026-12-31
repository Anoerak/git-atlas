import Foundation

// Counted words. The catalog holds the plural forms each language has.
func commitsText(_ count: Int) -> String { String(localized: "\(count) commits", bundle: .module) }
func filesText(_ count: Int) -> String { String(localized: "\(count) files", bundle: .module) }
func branchesText(_ count: Int) -> String { String(localized: "\(count) branches", bundle: .module) }
func andMoreText(_ count: Int) -> String { String(localized: "and \(count) more", bundle: .module) }

extension OperationKind {
  // The operation as a sentence names it.
  public var localizedName: String {
    switch self {
    case .merge: String(localized: "merge", bundle: .module)
    case .rebase: String(localized: "rebase", bundle: .module)
    case .cherryPick: String(localized: "cherry-pick", bundle: .module)
    case .revert: String(localized: "revert", bundle: .module)
    }
  }
}
