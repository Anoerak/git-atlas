//! Pins and the eye on a branch: what is kept for a repository apart from git. The pins are in a file of the app's own, per repository,
//! and the branches the graph draws are for this session only, as on macOS.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use atlas_core::commit::short_hash;
use atlas_core::graph_filter::BranchFilter;
use atlas_core::pins::{Pin, read_pins, setting_pin, toggling_branch, write_pins};
use gtk::glib;

use super::{Live, reload};
use crate::i18n::{n_, tr, tr_f};
use crate::ref_prompts::form;

const PLACEHOLDER: &str = n_("Why did you pin it? (optional)");

fn file() -> PathBuf {
    glib::user_config_dir().join("git-atlas").join("pins")
}

/// The pins of a repository, from the file.
pub(super) fn load(root: &Path) -> Vec<Pin> {
    read_pins(&file(), &root.to_string_lossy())
}

fn save(live: &Rc<Live>, hash: &str, subject: &str, note: Option<&str>) {
    let pins = setting_pin(&live.pins.borrow(), hash, subject, note, (glib::real_time() / 1000) as f64);
    // The pin stays for this session even when the file cannot be written, and the toast says it will not be there next time.
    if let Err(error) = write_pins(&file(), &live.root.to_string_lossy(), &pins) {
        live.ui.toast(&tr_f!("Could not save the pins: {error}", error = error));
    }
    live.pins.replace(pins.clone());
    live.view.set_pins(pins);
}

/// Asks for a note, then sets the commit aside. Dismissing the question leaves everything as it was.
pub(super) fn pin(live: &Rc<Live>, hash: String, subject: String) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let body = format!("{} {subject}", short_hash(&hash));
        let Some(values) = form(&live.ui, &tr("Pin this commit?"), &body, &tr("Pin"), &[PLACEHOLDER], &[], None).await
        else {
            return;
        };
        if !live.cancel.is_cancelled() {
            save(&live, &hash, &subject, Some(values[0].trim()));
        }
    });
}

pub(super) fn edit_note(live: &Rc<Live>, hash: String) {
    let Some(pin) = live.pins.borrow().iter().find(|pin| pin.hash == hash).cloned() else { return };
    let live = live.clone();
    glib::spawn_future_local(async move {
        let body = format!("{} {}", short_hash(&pin.hash), pin.subject);
        let Some(values) =
            form(&live.ui, &tr("Note for this pin"), &body, &tr("Save"), &[PLACEHOLDER], &[&pin.note], None).await
        else {
            return;
        };
        if !live.cancel.is_cancelled() {
            save(&live, &pin.hash, &pin.subject, Some(values[0].trim()));
        }
    });
}

pub(super) fn unpin(live: &Rc<Live>, hash: &str) {
    let subject = live.pins.borrow().iter().find(|pin| pin.hash == hash).map(|pin| pin.subject.clone());
    if let Some(subject) = subject {
        save(live, hash, &subject, None);
    }
}

/// The branches the graph draws. The graph is read again with them.
pub(super) fn set_branches(live: &Rc<Live>, filter: BranchFilter) {
    if *live.branches.borrow() == filter {
        return;
    }
    live.branches.replace(filter.clone());
    live.view.set_branch_filter(filter);
    reload(live);
}

/// The eye on a branch in the side panel.
pub(super) fn toggle_branch(live: &Rc<Live>, name: &str) {
    let Some(refs) = live.view.refs() else { return };
    let all: Vec<String> = refs.branches.iter().chain(&refs.remotes).map(|record| record.name.clone()).collect();
    let next = toggling_branch(&live.branches.borrow(), name, &all);
    set_branches(live, next);
}
