//! A review: comment, approve or ask for changes, with what to say.

use atlas_github::pull_write::{ReviewEvent, submit_review};
use gtk::prelude::*;

use super::form::{Form, caption, text_area, text_of};
use super::writes::Writes;
use crate::i18n::{n_, tr};

pub fn open(writes: &Writes) {
    let form = Form::new(n_("Review changes"), n_("Submit review"), false, 560);
    let (area, buffer) = text_area("", 160, false);
    form.add(&caption(n_("Your review")));
    form.add(&area);
    let mut first: Option<gtk::CheckButton> = None;
    let mut choices: Vec<(ReviewEvent, gtk::CheckButton)> = Vec::new();
    for event in ReviewEvent::ALL {
        let button = gtk::CheckButton::builder().label(tr(event.label())).build();
        match &first {
            Some(group) => button.set_group(Some(group)),
            None => {
                button.set_active(true);
                first = Some(button.clone());
            }
        }
        form.add(&button);
        choices.push((event, button));
    }
    let writes_in = writes.clone();
    form.on_accept(move |form| {
        let event =
            choices.iter().find(|(_, button)| button.is_active()).map_or(ReviewEvent::Comment, |(event, _)| *event);
        let text = text_of(&buffer);
        if event.needs_text() && text.trim().is_empty() {
            return form.fail(n_("Say what you think: a comment or a request for changes needs text."));
        }
        form.busy();
        let form = form.clone();
        writes_in.run(
            n_("Sending the review"),
            move |client, repo, number| submit_review(client, repo, number, event, &text),
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}
