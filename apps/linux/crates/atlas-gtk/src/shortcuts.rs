//! The keyboard shortcuts of the app in one table. `register` gives the application the ones that name an action, and the cheat sheet
//! (the main menu, Ctrl+? and Settings) lists all of them. The other keys are handled by the list or the box they belong to.

use crate::i18n::{n_, tr};
use std::cell::RefCell;

use adw::prelude::*;
use gtk::glib;

struct Item {
    title: &'static str,
    // In GTK's accelerator syntax; alternatives are separated by a bar.
    keys: &'static str,
    action: Option<&'static str>,
}

const fn plain(title: &'static str, keys: &'static str) -> Item {
    Item { title, keys, action: None }
}

const fn bound(title: &'static str, keys: &'static str, action: &'static str) -> Item {
    Item { title, keys, action: Some(action) }
}

// The sections follow the Shortcuts pane of the macOS app; what the Linux build does not have yet (Open with a key, Pin)
// is not listed. Fetch, Pull and Push take Ctrl+Shift where macOS takes Option+Command, because Ctrl+Alt+L locks the screen on KDE.
const SECTIONS: &[(&str, &[Item])] = &[
    (
        n_("Go"),
        &[
            bound(n_("Pull requests: Needs you"), "<Primary>1", "win.go-needs-you"),
            bound(n_("Inbox"), "<Primary>2", "win.go-inbox"),
            bound(n_("Graph"), "<Primary>3", "win.go-graph"),
            bound(n_("Changes"), "<Primary>4", "win.go-changes"),
            bound(n_("Compare two refs"), "<Primary>5", "win.go-compare"),
            bound(n_("Search the history"), "<Primary>6", "win.go-search"),
            bound(n_("Next repository of the window"), "<Primary>Page_Down", "win.next-repository"),
            bound(n_("Previous repository of the window"), "<Primary>Page_Up", "win.previous-repository"),
            bound(n_("Refresh pull requests and inbox"), "F5|<Primary>r", "win.refresh"),
            bound(
                n_("Filter pull requests or inbox; search the history on the other pages"),
                "<Primary>f",
                "win.filter",
            ),
        ],
    ),
    (
        n_("Panels"),
        &[
            bound(n_("Sidebar: show it and go in, again to hide it"), "<Primary>b|F9", "win.panel-sidebar"),
            bound(n_("Details of the commit, pull request or thread"), "<Primary>i", "win.panel-details"),
            bound(n_("Diff or conversation under the list"), "<Primary>j", "win.panel-bottom"),
            bound(n_("Commit message box"), "<Primary>m", "win.focus-commit"),
            bound(n_("Write the commit message with the assistant"), "<Primary><Shift>m", "win.write-message"),
        ],
    ),
    (
        n_("Git"),
        &[
            bound(n_("Fetch"), "<Primary><Shift>f", "win.fetch"),
            bound(n_("Pull"), "<Primary><Shift>l", "win.pull"),
            bound(n_("Push"), "<Primary><Shift>p", "win.push"),
            bound(n_("Lost and found: commits no branch reaches"), "<Alt><Shift>d", "win.lost-found"),
        ],
    ),
    (
        n_("Lists and file trees"),
        &[
            plain(n_("Move the highlight"), "Up|Down"),
            plain(n_("Lock the highlighted row, open a file, fold a folder"), "Return"),
            plain(n_("Close or open a folder of branches; from a branch, go up to its folder"), "Left|Right"),
            plain(n_("Open the menu of the highlighted row"), "Menu|<Shift>F10"),
            plain(n_("Move between the parts of the window"), "Tab|<Shift>Tab"),
            plain(n_("Close the diff or the conversation"), "Escape"),
        ],
    ),
    (
        n_("Changes"),
        &[
            plain(n_("Stage the highlighted file"), "s"),
            plain(n_("Unstage the highlighted file"), "u"),
            plain(n_("Commit, from the message box"), "<Primary>Return"),
            plain(n_("Leave the message box for the files"), "Escape"),
        ],
    ),
    (
        n_("Pull request conversation"),
        &[
            plain(n_("Send the comment, from the comment box"), "<Primary>Return"),
            plain(n_("Leave the comment box (the text is kept)"), "Escape"),
            plain(n_("Apply the change in a pull request dialog"), "<Primary>Return"),
        ],
    ),
    (
        n_("Inbox"),
        &[
            plain(n_("Mark the thread as done"), "d"),
            plain(n_("Mute the thread"), "m"),
            plain(n_("Unread"), "<Alt>u"),
            plain(n_("All"), "<Alt>a"),
            plain(n_("Participating"), "<Alt>p"),
        ],
    ),
    (
        n_("Graph"),
        &[
            plain(n_("Clear the focus on a branch"), "Escape"),
            plain(n_("Pin the highlighted commit, or take its pin off"), "p"),
            plain(n_("Open a run of folded commits"), "Return"),
        ],
    ),
    (
        n_("General"),
        &[
            bound(n_("Open a repository"), "<Primary>o", "win.open-repository"),
            bound(n_("Scan a folder for repositories"), "<Primary><Shift>o", "win.scan-folder"),
            bound(n_("New window"), "<Primary>n", "app.new-window"),
            plain(n_("Take the highlighted repository out of the list (asks first)"), "Delete"),
            bound(n_("Keyboard shortcuts"), "<Primary>question", "app.shortcuts"),
            bound(n_("Settings"), "<Primary>comma", "app.settings"),
            plain(n_("Open the main menu"), "F10"),
            bound(n_("Quit"), "<Primary>q", "app.quit"),
        ],
    ),
];

/// The table as plain data for the Shortcuts pane of Settings: each section with its titles and keys.
pub fn table() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    SECTIONS.iter().map(|(title, items)| (*title, items.iter().map(|item| (item.title, item.keys)).collect())).collect()
}

/// Gives the application the shortcuts of the table that name an action.
pub fn register(app: &adw::Application) {
    for item in SECTIONS.iter().flat_map(|(_, items)| items.iter()) {
        if let Some(action) = item.action {
            let keys: Vec<&str> = item.keys.split('|').collect();
            app.set_accels_for_action(action, &keys);
        }
    }
}

thread_local! {
    static OPEN: RefCell<Option<glib::WeakRef<adw::ShortcutsDialog>>> = const { RefCell::new(None) };
}

/// Opens the cheat sheet over `parent`; one that is already open stays the only one.
pub fn present(parent: &impl IsA<gtk::Widget>) {
    if OPEN.with(|open| open.borrow().as_ref().and_then(glib::WeakRef::upgrade)).is_some() {
        return;
    }
    let dialog = adw::ShortcutsDialog::new();
    for (title, items) in SECTIONS {
        let section = adw::ShortcutsSection::new(Some(&tr(title)));
        for item in *items {
            section.add(adw::ShortcutsItem::new(&tr(item.title), &item.keys.replace('|', " ")));
        }
        dialog.add(section);
    }
    dialog.connect_closed(|_| OPEN.with(|open| *open.borrow_mut() = None));
    OPEN.with(|open| *open.borrow_mut() = Some(dialog.downgrade()));
    dialog.present(Some(parent));
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::SECTIONS;

    #[test]
    fn no_key_is_given_to_two_actions() {
        let mut seen = HashSet::new();
        for item in SECTIONS.iter().flat_map(|(_, items)| items.iter()).filter(|item| item.action.is_some()) {
            for key in item.keys.split('|') {
                assert!(seen.insert(key), "{key} is given twice");
            }
        }
    }

    // GTK's own parser needs a display, so this only checks the shape: known modifiers in angle brackets, then a key name.
    #[test]
    fn every_key_of_an_action_is_written_as_modifiers_in_brackets_and_a_key_name() {
        for item in SECTIONS.iter().flat_map(|(_, items)| items.iter()).filter(|item| item.action.is_some()) {
            for key in item.keys.split('|') {
                let mut rest = key;
                while let Some(after) = rest.strip_prefix('<') {
                    let (name, tail) = after
                        .split_once('>')
                        .unwrap_or_else(|| panic!("{key} of {}: a bracket is not closed", item.title));
                    assert!(
                        ["Primary", "Shift", "Alt"].contains(&name),
                        "{key} of {}: {name} is not a modifier",
                        item.title
                    );
                    rest = tail;
                }
                assert!(
                    !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
                    "{key} of {}",
                    item.title
                );
            }
        }
    }

    #[test]
    fn the_table_for_settings_lists_every_section_and_item() {
        let table = super::table();
        assert_eq!(table.len(), SECTIONS.len());
        for ((title, rows), (section, items)) in table.iter().zip(SECTIONS) {
            assert_eq!(title, section);
            let wanted: Vec<_> = items.iter().map(|item| (item.title, item.keys)).collect();
            assert_eq!(*rows, wanted, "{section}");
        }
    }

    #[test]
    fn every_title_and_key_is_there_once() {
        let mut titles = HashSet::new();
        for (section, items) in SECTIONS {
            assert!(!items.is_empty(), "{section} is empty");
            for item in *items {
                assert!(!item.keys.is_empty() && !item.title.is_empty());
                assert!(titles.insert(item.title), "{} is listed twice", item.title);
            }
        }
    }
}
