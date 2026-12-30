//! The title and the description of a pull request, as the author wrote them (markdown, not the page GitHub draws from it).

use atlas_github::pull_actions::PullActions;
use atlas_github::pull_write::{PullEdit, edit_pull};
use gtk::prelude::*;

use super::form::{Form, caption, text_area, text_of};
use super::writes::Writes;
use crate::i18n::n_;

pub fn open(writes: &Writes, actions: &PullActions) {
    let form = Form::new(n_("Edit pull request"), n_("Save"), false, 620);
    let title = gtk::Entry::builder().text(&actions.title).max_length(256).build();
    let (area, buffer) = text_area(&actions.body, 240, true);
    form.add(&caption(n_("Title")));
    form.add(&title);
    form.add(&caption(n_("Description (markdown)")));
    form.add(&area);
    let (was_title, was_body) = (actions.title.clone(), actions.body.clone());
    let writes_in = writes.clone();
    form.on_accept(move |form| {
        let (new_title, new_body) = (title.text().trim().to_string(), text_of(&buffer));
        let edit = PullEdit {
            title: (new_title != was_title.trim()).then_some(new_title.clone()),
            body: (new_body != was_body).then_some(new_body),
            state: None,
        };
        if new_title.is_empty() {
            return form.fail(n_("The title is empty."));
        }
        if edit == PullEdit::default() {
            return form.finish(Ok(()));
        }
        form.busy();
        let form = form.clone();
        writes_in.run(
            n_("Saving the pull request"),
            move |client, repo, number| edit_pull(client, repo, number, &edit),
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}
