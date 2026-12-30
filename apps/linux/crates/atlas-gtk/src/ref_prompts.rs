//! The questions the menus of commits and refs ask before they run: a name, or a yes to something that cannot be taken back. The text
//! in them can come from git (a subject, a branch name), so it is shown as plain text and never as markup.

use adw::prelude::*;

use crate::i18n::tr;
use crate::window::Ui;

const CANCEL: &str = "cancel";
const GO: &str = "go";

fn dialog(heading: &str, body: &str, verb: &str) -> adw::AlertDialog {
    let dialog = adw::AlertDialog::new(Some(heading), Some(body));
    dialog.add_response(CANCEL, &tr("Cancel"));
    dialog.add_response(GO, verb);
    dialog.set_close_response(CANCEL);
    dialog
}

/// One or more lines of text to fill in, such as the name of a new branch. The values come back in the order of `fields`; None when
/// the user cancels. `initial` is a text to start from in each field, the first fields only when there are fewer, and the first is
/// selected so that typing replaces it. `error` is what was wrong with the last try, shown under the question.
pub async fn form(
    ui: &Ui,
    heading: &str,
    body: &str,
    verb: &str,
    fields: &[&str],
    initial: &[&str],
    error: Option<&str>,
) -> Option<Vec<String>> {
    let text = match error {
        Some(error) => format!("{body}\n\n{error}"),
        None => body.to_string(),
    };
    let dialog = dialog(heading, &text, verb);
    dialog.set_response_appearance(GO, adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some(GO));
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).build();
    let entries: Vec<gtk::Entry> = fields
        .iter()
        .map(|placeholder| gtk::Entry::builder().placeholder_text(tr(placeholder)).activates_default(true).build())
        .collect();
    for (entry, text) in entries.iter().zip(initial) {
        entry.set_text(text);
    }
    for entry in &entries {
        column.append(entry);
    }
    dialog.set_extra_child(Some(&column));
    // The dialog puts the keyboard on its default button when it opens, after anything set before: the entry takes it back once shown.
    if let Some(first) = entries.first() {
        first.connect_map(|entry| {
            let entry = entry.clone();
            gtk::glib::idle_add_local_once(move || {
                entry.grab_focus();
                entry.select_region(0, -1);
            });
        });
    }
    let answer = dialog.choose_future(Some(&ui.window)).await;
    (answer == GO).then(|| entries.iter().map(|entry| entry.text().to_string()).collect())
}

/// Whether to go ahead. A destructive question puts the red button on the verb and leaves Cancel as the answer to Return.
pub async fn confirm(ui: &Ui, heading: &str, body: &str, verb: &str, destructive: bool) -> bool {
    let dialog = dialog(heading, body, verb);
    if destructive {
        dialog.set_response_appearance(GO, adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some(CANCEL));
    } else {
        dialog.set_response_appearance(GO, adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some(GO));
    }
    dialog.choose_future(Some(&ui.window)).await == GO
}
