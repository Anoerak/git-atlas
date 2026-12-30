//! The actions the editor offers, in the order its picker lists them. Port of rebase-actions.swift.

use crate::rebase_model::RebaseAction;
use crate::text::n_;

#[derive(Debug, Clone, Copy)]
pub struct ActionInfo {
    pub action: RebaseAction,
    /// English texts marked for translation: the window translates them where it shows them.
    pub label: &'static str,
    pub hint: &'static str,
    /// The letter that sets the action on the row that is selected.
    pub key: char,
}

/// Drop sits apart at the end.
pub const ACTION_LIST: [ActionInfo; 6] = [
    ActionInfo { action: RebaseAction::Pick, label: n_("Pick"), hint: n_("Keep the commit as it is"), key: 'P' },
    ActionInfo {
        action: RebaseAction::Reword,
        label: n_("Reword"),
        hint: n_("Keep the changes, write a new message"),
        key: 'R',
    },
    ActionInfo {
        action: RebaseAction::Edit,
        label: n_("Edit"),
        hint: n_("Stop here so you can amend the commit"),
        key: 'E',
    },
    ActionInfo {
        action: RebaseAction::Squash,
        label: n_("Squash"),
        hint: n_("Meld into the commit below and combine both messages"),
        key: 'S',
    },
    ActionInfo {
        action: RebaseAction::Fixup,
        label: n_("Fixup"),
        hint: n_("Meld into the commit below and keep its message"),
        key: 'F',
    },
    ActionInfo {
        action: RebaseAction::Drop,
        label: n_("Drop"),
        hint: n_("Remove the commit and its changes"),
        key: 'D',
    },
];

pub fn action_info(action: RebaseAction) -> &'static ActionInfo {
    ACTION_LIST.iter().find(|info| info.action == action).unwrap_or(&ACTION_LIST[0])
}

pub fn action_for_key(key: char) -> Option<RebaseAction> {
    let key = key.to_ascii_uppercase();
    ACTION_LIST.iter().find(|info| info.key == key).map(|info| info.action)
}
