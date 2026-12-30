//! Who is asked to review: logins to add, and the ones still waited for with a button each to take the request back.

use atlas_github::pull_actions::PullActions;
use atlas_github::pull_write::{remove_reviewers, request_reviewers};
use gtk::prelude::*;

use super::form::{Form, caption};
use super::writes::Writes;
use crate::i18n::{n_, tr};

/// Logins as typed: separated by commas, spaces or lines.
pub(super) fn logins(text: &str) -> Vec<String> {
    text.split(|c: char| c == ',' || c.is_whitespace()).filter(|part| !part.is_empty()).map(str::to_string).collect()
}

pub fn open(writes: &Writes, actions: &PullActions) {
    let form = Form::new(n_("Reviewers"), n_("Request review"), false, 440);
    form.add(&caption(n_("Ask for a review from (user names, separated by commas or spaces)")));
    let entry = gtk::Entry::builder().placeholder_text("mira-k, priya").build();
    form.add(&entry);
    if !actions.reviewers.is_empty() {
        form.add(&caption(n_("Still waited for")));
        for login in &actions.reviewers {
            let line = gtk::Box::builder().spacing(8).build();
            line.append(
                &gtk::Label::builder().label(login).xalign(0.0).hexpand(true).css_classes(["convo-who"]).build(),
            );
            let take_back = gtk::Button::builder().label(tr("Take back")).css_classes(["flat"]).build();
            let (form_in, writes_in, who) = (form.clone(), writes.clone(), vec![login.clone()]);
            take_back.connect_clicked(move |_| {
                form_in.busy();
                let (form, who) = (form_in.clone(), who.clone());
                writes_in.run(
                    n_("Taking the request back"),
                    move |client, repo, number| remove_reviewers(client, repo, number, &who),
                    move |result| form.finish(result),
                );
            });
            line.append(&take_back);
            form.add(&line);
        }
    }
    let writes_in = writes.clone();
    form.on_accept(move |form| {
        let who = logins(&entry.text());
        if who.is_empty() {
            return form.fail(n_("Type at least one login."));
        }
        form.busy();
        let form = form.clone();
        writes_in.run(
            n_("Asking for a review"),
            move |client, repo, number| request_reviewers(client, repo, number, &who),
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}

#[cfg(test)]
mod tests {
    use super::logins;

    #[test]
    fn logins_split_on_commas_spaces_and_lines() {
        assert_eq!(logins("mira-k, priya\n devon,,"), ["mira-k", "priya", "devon"]);
        assert!(logins("  , \n").is_empty());
    }
}
