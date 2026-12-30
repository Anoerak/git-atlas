//! The box at the end of the page: a comment to write, the review, and closing or reopening. What is typed is kept per pull request
//! while the page is drawn again, so a refresh or a new comment from someone else does not take it away.

use std::cell::RefCell;
use std::collections::HashMap;

use adw::prelude::*;
use atlas_github::pull_actions::PullActions;
use atlas_github::pull_detail::Lifecycle;
use atlas_github::pull_write::{PullEdit, PullState, add_comment, edit_pull};
use gtk::{gdk, glib};

use super::form::text_of;
use super::{review_dialog, writes::Writes};
use crate::i18n::{n_, tr, tr_f};

thread_local! {
    static DRAFTS: RefCell<HashMap<String, String>> = RefCell::default();
}

fn key(writes: &Writes) -> String {
    format!("{}#{}", writes.repo(), writes.number())
}

pub fn build(writes: &Writes, actions: Option<&PullActions>) -> gtk::Widget {
    let boxed =
        gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["convo-box", "convo-compose"]).build();
    let head = gtk::Box::builder().css_classes(["convo-head"]).build();
    head.append(&gtk::Label::builder().label(tr("Add a comment")).xalign(0.0).css_classes(["convo-who"]).build());
    boxed.append(&head);
    let view = gtk::TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .accepts_tab(false)
        .top_margin(8)
        .bottom_margin(8)
        .left_margin(12)
        .right_margin(12)
        .css_classes(["convo-input"])
        .build();
    let draft = DRAFTS.with(|drafts| drafts.borrow().get(&key(writes)).cloned().unwrap_or_default());
    view.buffer().set_text(&draft);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&view)
        .min_content_height(88)
        .max_content_height(260)
        .propagate_natural_height(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    boxed.append(&scroll);

    let buttons = gtk::Box::builder()
        .spacing(8)
        .halign(gtk::Align::End)
        .margin_top(6)
        .margin_bottom(8)
        .margin_end(10)
        .margin_start(10)
        .build();
    let send = gtk::Button::builder()
        .label(tr("Comment"))
        .tooltip_text(tr("Send the comment (Ctrl+Enter)"))
        .css_classes(["suggested-action"])
        .sensitive(!draft.trim().is_empty())
        .build();
    if let Some(actions) = actions {
        if actions.lifecycle != Lifecycle::Merged && actions.can_update {
            let closed = actions.lifecycle == Lifecycle::Closed;
            let toggle = gtk::Button::builder()
                .label(if closed { tr("Reopen pull request") } else { tr("Close pull request") })
                .build();
            let writes_in = writes.clone();
            toggle.connect_clicked(move |_| ask_state(&writes_in, closed));
            buttons.append(&toggle);
        }
        if actions.is_open() {
            let review = gtk::Button::builder()
                .label(tr("Review…"))
                .tooltip_text(tr("Approve, ask for changes or comment as a review"))
                .build();
            let writes_in = writes.clone();
            review.connect_clicked(move |_| review_dialog::open(&writes_in));
            buttons.append(&review);
        }
    }
    buttons.append(&send);
    boxed.append(&buttons);

    let buffer = view.buffer();
    let (writes_in, send_in) = (writes.clone(), send.clone());
    buffer.connect_changed(move |buffer| {
        let text = text_of(buffer);
        send_in.set_sensitive(!text.trim().is_empty());
        DRAFTS.with(|drafts| {
            let mut drafts = drafts.borrow_mut();
            if text.is_empty() {
                drafts.remove(&key(&writes_in));
            } else {
                drafts.insert(key(&writes_in), text);
            }
        });
    });
    let post = {
        let (writes, buffer, view) = (writes.clone(), view.buffer(), view.clone());
        move || {
            let text = text_of(&buffer);
            if text.trim().is_empty() {
                return;
            }
            view.set_sensitive(false);
            let (buffer, view) = (buffer.clone(), view.clone());
            writes.run(
                n_("Posting the comment"),
                move |client, repo, number| add_comment(client, repo, number, &text),
                move |result| {
                    view.set_sensitive(true);
                    if result.is_ok() {
                        buffer.set_text("");
                    }
                },
            );
        }
    };
    let post_now = post.clone();
    send.connect_clicked(move |_| post_now());
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, state| {
        if matches!(key, gdk::Key::Return | gdk::Key::KP_Enter) && state.contains(gdk::ModifierType::CONTROL_MASK) {
            post();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    view.add_controller(keys);
    // Escape in the box leaves it instead of closing the whole panel.
    let leave = gtk::EventControllerKey::new();
    leave.connect_key_pressed(|controller, key, _, _| {
        if key == gdk::Key::Escape {
            if let Some(widget) = controller.widget()
                && let Some(window) = widget.root().and_then(|root| root.downcast::<gtk::Window>().ok())
            {
                GtkWindowExt::set_focus(&window, None::<&gtk::Widget>);
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    view.add_controller(leave);
    boxed.upcast()
}

/// Closing asks first; reopening does not.
fn ask_state(writes: &Writes, reopen: bool) {
    if reopen {
        writes.run(
            n_("Reopening the pull request"),
            |client, repo, number| {
                edit_pull(client, repo, number, &PullEdit { state: Some(PullState::Open), ..PullEdit::default() })
            },
            |_| {},
        );
        return;
    }
    let dialog = adw::AlertDialog::new(
        Some(&tr_f!("Close pull request #{number}?", number = writes.number())),
        Some(&tr("It cannot be merged until it is reopened.")),
    );
    dialog.add_response("cancel", &tr("Cancel"));
    dialog.add_response("close", &tr("Close pull request"));
    dialog.set_response_appearance("close", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    let writes = writes.clone();
    glib::spawn_future_local(async move {
        if dialog.choose_future(Some(writes.anchor())).await == "close" {
            writes.run(
                n_("Closing the pull request"),
                |client, repo, number| {
                    edit_pull(client, repo, number, &PullEdit { state: Some(PullState::Closed), ..PullEdit::default() })
                },
                |_| {},
            );
        }
    });
}
