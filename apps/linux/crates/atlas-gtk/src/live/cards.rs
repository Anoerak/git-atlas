//! The hover cards of a repository: the reader that owns the repository gives the folder to read and the token that stops a read when
//! the window closes.

use super::find;

pub(super) fn commit(id: u64, hash: &str) -> Option<gtk::Widget> {
    let live = find(id)?;
    Some(crate::hover::commit_card(live.root.clone(), live.cancel.clone(), hash.to_string()))
}

pub(super) fn branch(id: u64, name: &str) -> Option<gtk::Widget> {
    let live = find(id)?;
    Some(crate::hover::branch_card(live.root.clone(), live.cancel.clone(), name.to_string()))
}
