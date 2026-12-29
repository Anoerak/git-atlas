//! The Notch pane: what the Git Atlas widget in the bar shows. The widget (a plugin of the Omarchy shell, a Plasma widget or a GNOME
//! Shell extension) reads the feed Git Atlas writes (see `crate::feed`); this pane only chooses which live activities go into that feed.

use adw::prelude::*;
use atlas_github::activity::Kind;

use crate::i18n::{n_, tr};
use crate::settings::rows::{Persist, switch};
use crate::settings::{Settings, kinds};

const KINDS: [(Kind, &str, &str); 6] = [
    (Kind::Operation, n_("Rebase, merge or cherry-pick stopped"), n_("Stays in the bar while it waits for you")),
    (Kind::Push, n_("Push in progress"), ""),
    (Kind::Sync, n_("Fetch or pull in progress"), ""),
    (Kind::Checks, n_("Checks on my pull requests"), n_("Running, and a tick for 5 seconds when they pass")),
    (Kind::Merged, n_("Pull request merged"), n_("Shows for 6 seconds")),
    (Kind::ReviewRequested, n_("Review requested"), n_("Shows for 6 seconds")),
];

const WIDGET: &str = n_(
    "The widget is a plugin of the Omarchy shell, a Plasma widget or a GNOME Shell extension, in shell/ in the source. It reads the feed Git Atlas writes while it runs, so it shows nothing for a Git Atlas that is closed.",
);

/// The preview stays at the top while the switches below it scroll, so that it can be watched as they are changed.
pub fn page(settings: &Settings, persist: &Persist) -> gtk::Widget {
    let widget = adw::PreferencesGroup::builder().title(tr("Bar widget")).description(tr(WIDGET)).build();
    widget.add(&switch(
        n_("Show live activities"),
        n_("A stopped rebase or merge, a push, checks running and a review asked of you, in the bar beside the count of what needs you."),
        settings.activities(),
        { let s = settings.clone(); move |on| s.set_activities(on) },
        persist,
    ));

    let group = adw::PreferencesGroup::builder().title(tr("Live activities")).build();
    for (kind, title, hint) in KINDS {
        group.add(&switch(
            title,
            hint,
            kinds::has(&settings.activity_kinds(), kind),
            {
                let s = settings.clone();
                move |on| s.set_activity_kinds(kinds::with(&s.activity_kinds(), kind, on).as_str())
            },
            persist,
        ));
    }
    // The kinds keep their choice while the master switch is off, and show greyed out.
    group.set_sensitive(settings.activities());
    settings.connect_activities_notify({
        let group = group.downgrade();
        move |settings| {
            if let Some(group) = group.upgrade() {
                group.set_sensitive(settings.activities());
            }
        }
    });

    let page = adw::PreferencesPage::builder().vexpand(true).build();
    page.add(&widget);
    page.add(&group);

    let preview = adw::Clamp::builder()
        .maximum_size(600)
        .margin_top(12)
        .margin_bottom(6)
        .margin_start(17)
        .margin_end(17)
        .child(&super::notch_preview::group(settings))
        .build();
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    column.append(&preview);
    column.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    column.append(&page);
    column.upcast()
}
