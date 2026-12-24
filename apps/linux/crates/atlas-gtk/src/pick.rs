//! What a menu of a commit or of a ref asks for. The menus only say what was chosen; the window turns it into a question or a run.

use atlas_core::ref_actions::{CheckoutKind, ResetMode};

// CherryPick is what git calls it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum Pick {
    Checkout { target: String, kind: CheckoutKind },
    CreateBranch { at: String },
    CreateTag { at: String },
    /// `name` is what is merged in, as the question shows it.
    Merge { target: String, name: String },
    CherryPick { hash: String, subject: String, is_merge: bool },
    Revert { hash: String, subject: String, is_merge: bool },
    Reset { hash: String, subject: String, mode: ResetMode },
    DeleteBranch { name: String },
    DeleteTag { name: String },
    OpenOnRemote { hash: String },
    /// Two refs for the Compare page: `base` is what `target` is compared with.
    CompareRefs { base: String, target: String },
    /// A commit kept to be compared with the next one that is chosen.
    SelectForCompare { hash: String },
    CompareWithSelected { selected: String, hash: String },
}
