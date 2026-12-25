//! The keyboard shortcuts of the app in one table. `register` gives the application the ones that name an action, and the cheat sheet
//! (the main menu, Ctrl+? and Settings) lists all of them. The other keys are handled by the list or the box they belong to.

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
        "Go",
        &[
            bound("Pull requests: Needs you", "<Primary>1", "win.go-needs-you"),
            bound("Inbox", "<Primary>2", "win.go-inbox"),
            bound("Graph", "<Primary>3", "win.go-graph"),
            bound("Changes", "<Primary>4", "win.go-changes"),
            bound("Compare two refs", "<Primary>5", "win.go-compare"),
            bound("Search the history", "<Primary>6", "win.go-search"),
            bound("Next repository of the window", "<Primary>Page_Down", "win.next-repository"),
            bound("Previous repository of the window", "<Primary>Page_Up", "win.previous-repository"),
            bound("Refresh pull requests and inbox", "F5|<Primary>r", "win.refresh"),
            bound("Filter pull requests or inbox; search the history on the other pages", "<Primary>f", "win.filter"),
        ],
    ),
    (
        "Panels",
        &[
            bound("Sidebar: show it and go in, again to hide it", "<Primary>b|F9", "win.panel-sidebar"),
            bound("Details of the commit, pull request or thread", "<Primary>i", "win.panel-details"),
            bound("Diff or conversation under the list", "<Primary>j", "win.panel-bottom"),
            bound("Commit message box", "<Primary>m", "win.focus-commit"),
        ],
    ),
    (
        "Git",
        &[
            bound("Fetch", "<Primary><Shift>f", "win.fetch"),
            bound("Pull", "<Primary><Shift>l", "win.pull"),
            bound("Push", "<Primary><Shift>p", "win.push"),
            bound("Lost and found: commits no branch reaches", "<Alt><Shift>d", "win.lost-found"),
        ],
    ),
    (
        "Lists and file trees",
        &[
            plain("Move the highlight", "Up|Down"),
            plain("Lock the highlighted row, open a file, fold a folder", "Return"),
            plain("Close or open a folder of branches; from a branch, go up to its folder", "Left|Right"),
            plain("Open the menu of the highlighted row", "Menu|<Shift>F10"),
            plain("Move between the parts of the window", "Tab|<Shift>Tab"),
            plain("Close the diff or the conversation", "Escape"),
        ],
    ),
    (
        "Changes",
        &[
            plain("Stage the highlighted file", "s"),
            plain("Unstage the highlighted file", "u"),
            plain("Commit, from the message box", "<Primary>Return"),
            plain("Leave the message box for the files", "Escape"),
        ],
    ),
    (
        "Pull request conversation",
        &[
            plain("Send the comment, from the comment box", "<Primary>Return"),
            plain("Leave the comment box (the text is kept)", "Escape"),
            plain("Apply the change in a pull request dialog", "<Primary>Return"),
        ],
    ),
    (
        "Inbox",
        &[
            plain("Mark the thread as done", "d"),
            plain("Mute the thread", "m"),
            plain("Unread", "<Alt>u"),
            plain("All", "<Alt>a"),
            plain("Participating", "<Alt>p"),
        ],
    ),
    (
        "Graph",
        &[
            plain("Clear the focus on a branch", "Escape"),
            plain("Pin the highlighted commit, or take its pin off", "p"),
            plain("Open a run of folded commits", "Return"),
        ],
    ),
    (
        "General",
        &[
            bound("Open a repository", "<Primary>o", "win.open-repository"),
            bound("New window", "<Primary>n", "app.new-window"),
            bound("Keyboard shortcuts", "<Primary>question", "app.shortcuts"),
            bound("Settings", "<Primary>comma", "app.settings"),
            plain("Open the main menu", "F10"),
            bound("Quit", "<Primary>q", "app.quit"),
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
        let section = adw::ShortcutsSection::new(Some(title));
        for item in *items {
            section.add(adw::ShortcutsItem::new(item.title, &item.keys.replace('|', " ")));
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
                    let (name, tail) = after.split_once('>').unwrap_or_else(|| panic!("{key} of {}: a bracket is not closed", item.title));
                    assert!(["Primary", "Shift", "Alt"].contains(&name), "{key} of {}: {name} is not a modifier", item.title);
                    rest = tail;
                }
                assert!(!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'), "{key} of {}", item.title);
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
