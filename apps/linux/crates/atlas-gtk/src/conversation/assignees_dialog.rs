//! Who a pull request is assigned to: the people the repository lets it be assigned to, as a list of boxes to tick narrowed by what is
//! typed above it, and a line for a login that the list does not have (it holds the first fifty).

use atlas_github::pull_actions::PullActions;
use atlas_github::pull_write::{add_assignees, remove_assignees};
use gtk::prelude::*;

use super::form::{Form, caption};
use super::reviewers_dialog::logins;
use super::writes::Writes;
use crate::i18n::{n_, tr, tr_f};

/// What to add and what to take off to go from `was` to `wanted`.
pub(super) fn changes(was: &[String], wanted: &[String]) -> (Vec<String>, Vec<String>) {
    let add = wanted.iter().filter(|login| !was.contains(login)).cloned().collect();
    let remove = was.iter().filter(|login| !wanted.contains(login)).cloned().collect();
    (add, remove)
}

pub fn open(writes: &Writes, actions: &PullActions) {
    let form = Form::new(n_("Assignees"), n_("Apply"), false, 460);
    let search = gtk::SearchEntry::builder().placeholder_text(tr("Filter the people")).build();
    let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).css_classes(["boxed-list"]).build();
    // Someone assigned who is beyond the first fifty is still shown, so that they can be taken off.
    let unlisted = actions
        .assignees
        .iter()
        .filter(|login| !actions.assignable.iter().any(|known| &known.login == *login))
        .map(|login| (login.clone(), String::new()));
    let people: Vec<(String, String)> =
        unlisted.chain(actions.assignable.iter().map(|person| (person.login.clone(), person.name.clone()))).collect();
    let mut rows: Vec<(String, gtk::CheckButton, gtk::ListBoxRow)> = Vec::new();
    for (login, name) in &people {
        let tick =
            gtk::CheckButton::builder().active(actions.assignees.contains(login)).valign(gtk::Align::Center).build();
        let line = gtk::Box::builder().spacing(10).margin_top(6).margin_bottom(6).margin_start(8).margin_end(8).build();
        line.append(&tick);
        line.append(&gtk::Label::builder().label(login).xalign(0.0).css_classes(["convo-who"]).build());
        if !name.is_empty() {
            line.append(
                &gtk::Label::builder()
                    .label(name)
                    .xalign(0.0)
                    .hexpand(true)
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .css_classes(["convo-dim"])
                    .build(),
            );
        }
        let row = gtk::ListBoxRow::builder().child(&line).activatable(true).build();
        let toggled = tick.clone();
        row.connect_activate(move |_| toggled.set_active(!toggled.is_active()));
        list.append(&row);
        rows.push((format!("{} {}", login.to_lowercase(), name.to_lowercase()), tick, row));
    }
    if people.is_empty() {
        form.add(&caption(&tr_f!(
            "{service} listed nobody this pull request can be assigned to.",
            service = atlas_github::hosts::service()
        )));
    }
    let shown: Vec<(String, gtk::ListBoxRow)> = rows.iter().map(|(text, _, row)| (text.clone(), row.clone())).collect();
    search.connect_search_changed(move |entry| {
        let wanted = entry.text().to_lowercase();
        for (text, row) in &shown {
            row.set_visible(wanted.is_empty() || text.contains(&wanted));
        }
    });
    form.add(&search);
    form.add(
        &gtk::ScrolledWindow::builder()
            .child(&list)
            .min_content_height(60)
            .max_content_height(300)
            .propagate_natural_height(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build(),
    );
    form.add(&caption(n_("Someone not in the list (user names, separated by commas or spaces)")));
    let other = gtk::Entry::builder().placeholder_text("mira-k").build();
    form.add(&other);
    let (was, logins_listed) =
        (actions.assignees.clone(), people.iter().map(|(login, _)| login.clone()).collect::<Vec<_>>());
    let writes_in = writes.clone();
    form.on_accept(move |form| {
        let mut wanted: Vec<String> = logins_listed
            .iter()
            .zip(&rows)
            .filter(|(_, (_, tick, _))| tick.is_active())
            .map(|(login, _)| login.clone())
            .collect();
        for login in logins(&other.text()) {
            let login = login.trim_start_matches('@').to_string();
            if !wanted.contains(&login) {
                wanted.push(login);
            }
        }
        let (add, remove) = changes(&was, &wanted);
        if add.is_empty() && remove.is_empty() {
            return form.finish(Ok(()));
        }
        form.busy();
        let form = form.clone();
        writes_in.run(
            n_("Changing the assignees"),
            move |client, repo, number| {
                if !add.is_empty() {
                    add_assignees(client, repo, number, &add)?;
                }
                if !remove.is_empty() {
                    remove_assignees(client, repo, number, &remove)?;
                }
                Ok(())
            },
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}

#[cfg(test)]
mod tests {
    use super::changes;

    fn names(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn only_the_difference_is_sent() {
        assert_eq!(changes(&names(&["a", "b"]), &names(&["b", "c"])), (names(&["c"]), names(&["a"])));
        assert_eq!(changes(&names(&["a"]), &names(&["a"])), (vec![], vec![]));
        assert_eq!(changes(&[], &names(&["a", "b"])), (names(&["a", "b"]), vec![]));
        assert_eq!(changes(&names(&["a"]), &[]), (vec![], names(&["a"])));
    }
}
