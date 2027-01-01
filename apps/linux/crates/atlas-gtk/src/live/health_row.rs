//! One branch of the Branch health list: a tick, its name, what is said about it, its counts, its author and its age.

use atlas_core::health_model::{HealthBranch, HealthKind};
use gtk::glib;
use gtk::prelude::*;

use crate::age::{absolute_text, age_text};
use crate::i18n::{n_, tr, tr_f};
use crate::icons;

fn dim(text: &str, width: i32) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["dim-label"])
        .build();
    if width > 0 {
        label.set_width_request(width);
        label.set_max_width_chars(1);
    }
    label
}

fn tag(text: &str, tip: &str, tone: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(tr(text))
        .tooltip_text(tr(tip))
        .valign(gtk::Align::Center)
        .css_classes(["health-tag", tone])
        .build()
}

/// `base` names what the branch is compared with; `on_tick` is called with the new state of the tick.
pub(super) fn build(
    branch: &HealthBranch,
    base: &str,
    ticked: bool,
    now: i64,
    zone: &glib::TimeZone,
    on_tick: impl Fn(bool) + 'static,
) -> gtk::Box {
    let line = gtk::Box::builder().spacing(10).css_classes(["dialog-row"]).build();
    let check = gtk::CheckButton::builder()
        .active(ticked && branch.is_deletable())
        .sensitive(branch.is_deletable())
        .valign(gtk::Align::Center)
        .build();
    check.update_property(&[gtk::accessible::Property::Label(&tr_f!("Select {name}", name = branch.name))]);
    if let Some(reason) = branch.protected_reason {
        check.set_tooltip_text(Some(reason));
    }
    check.connect_toggled(move |check| on_tick(check.is_active()));
    line.append(&check);
    let kind = gtk::Image::from_icon_name(if branch.kind == HealthKind::Remote { icons::CLOUD } else { icons::BRANCH });
    kind.add_css_class("dim-label");
    line.append(&kind);
    let name = gtk::Label::builder()
        .label(&branch.name)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::Middle)
        .css_classes(["monospace"])
        .tooltip_text(&branch.name)
        .build();
    line.append(&name);
    // A branch that cannot go says why and nothing else: the chips are for the ones that can.
    if let Some(reason) = branch.protected_reason {
        let why = gtk::Box::builder().spacing(5).css_classes(["dim-label"]).build();
        why.append(&gtk::Image::from_icon_name("changes-prevent-symbolic"));
        why.append(&gtk::Label::new(Some(&tr(reason))));
        why.set_tooltip_text(Some(&tr("Git Atlas does not delete this branch from here")));
        line.append(&why);
    } else {
        if branch.merged {
            line.append(&tag("Merged", &tr_f!("Every commit is already in {base}", base = base), "tone-merged"));
        }
        if branch.gone {
            line.append(&tag(
                "Gone",
                "The remote branch it tracked was deleted, usually after a pull request was merged",
                "tone-running",
            ));
        }
        if branch.stale {
            line.append(&tag(
                "Stale",
                &tr_f!("No commit since {date}", date = absolute_text(branch.time, zone)),
                "tone-muted",
            ));
        }
        if branch.local_only {
            line.append(&tag(
                n_("Local only"),
                n_("Has commits that exist on no remote and in no other branch"),
                "tone-failing",
            ));
        }
    }
    if let (Some(ahead), Some(behind)) = (branch.ahead, branch.behind) {
        let counts = gtk::Label::builder()
            .label(format!("\u{2191}{ahead} \u{2193}{behind}"))
            .css_classes(["dim-label", "monospace"])
            .build();
        counts.set_tooltip_text(Some(&tr_f!(
            "{ahead} commits that {base} does not have, and {behind} that it has and this branch does not",
            ahead = ahead,
            base = base,
            behind = behind
        )));
        line.append(&counts);
    }
    let age = dim(&age_text(branch.time, now, zone, false), 92);
    age.set_xalign(1.0);
    age.set_tooltip_text(Some(&absolute_text(branch.time, zone)));
    line.append(&age);
    let author = dim(&branch.author, 110);
    author.set_tooltip_text(Some(&branch.author));
    line.append(&author);
    line
}
