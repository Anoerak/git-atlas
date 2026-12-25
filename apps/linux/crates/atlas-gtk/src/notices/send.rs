//! Hands a notice to GLib, which gives it to the desktop's notification service. The buttons and a click on the banner run the
//! application action `notice` with the target as its parameter.

use adw::prelude::*;
use atlas_github::notice_plan::{Level, Plan};
use gtk::gio;

fn priority(level: Level) -> gio::NotificationPriority {
    match level {
        Level::TimeSensitive => gio::NotificationPriority::High,
        Level::Active => gio::NotificationPriority::Normal,
        Level::Passive => gio::NotificationPriority::Low,
    }
}

pub fn deliver(app: &adw::Application, plan: &Plan) {
    let note = gio::Notification::new(&plan.title);
    note.set_body(Some(&plan.body));
    note.set_priority(priority(plan.level));
    if let Some(id) = app.application_id() {
        note.set_icon(&gio::ThemedIcon::new(&id));
    }
    note.set_default_action_and_target_value("app.notice", Some(&plan.open.encode().to_variant()));
    for action in &plan.actions {
        note.add_button_with_target_value(&action.title, "app.notice", Some(&action.target.encode().to_variant()));
    }
    // The same id replaces the notice that is still shown, so a stop that repeats is one banner.
    app.send_notification(Some(&plan.id), &note);
}
