//! The questions Pull and Push ask in the middle of a run, and the dialog for a run that stopped. They are alerts over the window; the
//! text in them comes from git, so it is shown as plain text and never as markup.

use adw::prelude::*;
use atlas_core::operation::OperationKind;
use atlas_core::operation_actions::abort_warning;
use atlas_core::remote_actions::CombineHow;

use crate::i18n::{tr, tr_f};
use crate::window::Ui;

const CANCEL: &str = "cancel";

fn alert(heading: &str, body: &str) -> adw::AlertDialog {
    let dialog = adw::AlertDialog::new(Some(heading), Some(body));
    dialog.add_response(CANCEL, &tr("Cancel"));
    dialog.set_close_response(CANCEL);
    dialog
}

async fn answer(ui: &Ui, dialog: &adw::AlertDialog) -> String {
    dialog.clone().choose_future(Some(&ui.window)).await.to_string()
}

/// How to combine a branch and its upstream when both have new commits; None when the user cancels.
pub async fn combine(ui: &Ui, branch: &str) -> Option<CombineHow> {
    let dialog = alert(
        &tr("Combine with the upstream branch?"),
        &tr_f!(
            "{branch} and its upstream branch both have new commits. How should they be combined?\n\nMerge keeps both histories and adds a merge commit. Rebase replays your commits on top of theirs and rewrites them.",
            branch = branch
        ),
    );
    dialog.add_response("merge", "Merge");
    dialog.add_response("rebase", "Rebase");
    dialog.set_default_response(Some("merge"));
    match answer(ui, &dialog).await.as_str() {
        "merge" => Some(CombineHow::Merge),
        "rebase" => Some(CombineHow::Rebase),
        _ => None,
    }
}

/// Which remote a branch with no upstream goes to; None when the user cancels.
pub async fn remote(ui: &Ui, branch: &str, remotes: &[String]) -> Option<String> {
    choose_remote(
        ui,
        &tr_f!("Publish {branch}?", branch = branch),
        &tr("Which remote should it go to? It becomes the upstream of the branch."),
        &tr("Publish"),
        remotes,
    )
    .await
}

/// One of the remotes, picked from a list with `verb` on the button; None when the user cancels.
pub async fn choose_remote(ui: &Ui, heading: &str, body: &str, verb: &str, remotes: &[String]) -> Option<String> {
    let dialog = alert(heading, body);
    let names: Vec<&str> = remotes.iter().map(String::as_str).collect();
    let choice = gtk::DropDown::from_strings(&names);
    dialog.set_extra_child(Some(&choice));
    dialog.add_response("go", verb);
    dialog.set_response_appearance("go", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("go"));
    (answer(ui, &dialog).await == "go").then(|| remotes.get(choice.selected() as usize).cloned()).flatten()
}

/// Whether to replace the remote copy of a branch that was rewritten here.
pub async fn force(ui: &Ui, branch: &str) -> bool {
    let dialog = alert(
        &tr_f!("Force push {branch}?", branch = branch),
        &tr(
            "The branch was rewritten here (by a rebase or a reset), so the remote copy has to be replaced. Git Atlas pushes with --force-with-lease: it refuses if somebody else pushed since your last fetch.",
        ),
    );
    dialog.add_response("force", &tr("Force push"));
    dialog.set_response_appearance("force", adw::ResponseAppearance::Destructive);
    answer(ui, &dialog).await == "force"
}

/// Whether to give up a merge, rebase, cherry-pick or revert that git stopped in. What was resolved so far is lost, so it asks.
pub async fn abort(ui: &Ui, kind: OperationKind) -> bool {
    let word = kind.name();
    let dialog = alert(&tr_f!("Abort the {word}?", word = word), &tr(abort_warning(kind)));
    dialog.add_response("abort", &tr_f!("Abort {word}", word = word));
    dialog.set_response_appearance("abort", adw::ResponseAppearance::Destructive);
    answer(ui, &dialog).await == "abort"
}

/// A run that stopped: what Git Atlas says about it, and below it what git printed when that is more than one line.
pub fn failed(ui: &Ui, title: &str, message: &str, output: Option<&str>) {
    let dialog = adw::AlertDialog::new(Some(title), Some(message));
    dialog.add_response("close", &tr("Close"));
    dialog.set_close_response("close");
    dialog.set_default_response(Some("close"));
    if let Some(output) = output.filter(|text| !text.trim().is_empty()) {
        let text = gtk::Label::builder()
            .label(output.trim_end())
            .selectable(true)
            .xalign(0.0)
            .wrap(true)
            .css_classes(["monospace"])
            .build();
        let scroll = gtk::ScrolledWindow::builder()
            .child(&text)
            .min_content_height(80)
            .max_content_height(240)
            .propagate_natural_height(true)
            .build();
        dialog.set_extra_child(Some(&scroll));
    }
    dialog.present(Some(&ui.window));
}
