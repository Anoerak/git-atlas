//! What a menu of a commit or of a ref asks for. The menus only say what was chosen; the window turns it into a question or a run.

use atlas_core::ref_actions::{CheckoutKind, ResetMode};

// CherryPick is what git calls it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum Pick {
    Checkout {
        target: String,
        kind: CheckoutKind,
    },
    CreateBranch {
        at: String,
    },
    CreateTag {
        at: String,
    },
    /// `name` is what is merged in, as the question shows it.
    Merge {
        target: String,
        name: String,
    },
    CherryPick {
        hash: String,
        subject: String,
        is_merge: bool,
    },
    Revert {
        hash: String,
        subject: String,
        is_merge: bool,
    },
    Reset {
        hash: String,
        subject: String,
        mode: ResetMode,
    },
    DeleteBranch {
        name: String,
    },
    DeleteTag {
        name: String,
    },
    RenameBranch {
        name: String,
    },
    /// `name` is the branch as the remote knows it or with the remote's name in front.
    DeleteRemoteBranch {
        remote: String,
        name: String,
    },
    /// The remote is asked for, or taken when there is only one.
    PushTag {
        name: String,
    },
    /// A stash is named by its commit: its number in the list moves when another is made or dropped.
    ApplyStash {
        hash: String,
    },
    PopStash {
        hash: String,
    },
    DropStash {
        hash: String,
        reference: String,
    },
    OpenOnRemote {
        hash: String,
    },
    /// Two refs for the Compare page: `base` is what `target` is compared with.
    CompareRefs {
        base: String,
        target: String,
    },
    /// A commit kept to be compared with the next one that is chosen.
    SelectForCompare {
        hash: String,
    },
    CompareWithSelected {
        selected: String,
        hash: String,
    },
    /// A commit set aside to come back to: a note is asked for first. Pins are kept in the app's settings and never in git.
    PinCommit {
        hash: String,
        subject: String,
    },
    UnpinCommit {
        hash: String,
    },
    EditPinNote {
        hash: String,
    },
    /// A pull request from this local branch, opened on the host.
    OpenPullRequest {
        name: String,
    },
    /// The eye on a branch: hides it from the graph, or shows it again.
    ToggleBranch {
        name: String,
    },
    /// The branch that is checked out, replayed on top of `onto`; `name` is how the question shows it.
    Rebase {
        onto: String,
        name: String,
    },
    /// The same, in the editor where each commit gets an action and the rows can be moved.
    RebaseInteractive {
        onto: String,
    },
    /// A local branch moved to a commit: a dialog says what that does before anything moves.
    MoveBranchHere {
        branch: String,
        hash: String,
    },
    /// A commit put on another local branch on a copy, after a dialog that shows the result.
    PickOnto {
        hash: String,
        target: String,
    },
    /// Where a commit went, read-only.
    WhereWent {
        hash: String,
    },
    /// The commits of a ref up to the branch that is checked out, as Markdown.
    ReleaseNotes {
        from: String,
    },
}
