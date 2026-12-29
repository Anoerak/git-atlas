//! The preview at the top of the Notch pane: the bar as the widget draws it with the switches as they are now, going through sample
//! activities one after the other, with the tray icon and the system banner the other two places would show. It follows the switches
//! at once, and its timer and its listeners exist only while the pane is on screen.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;

use super::notch_sample::{self, Bar, Sample};
use crate::i18n::tr;
use crate::icon_variants;
use crate::settings::Settings;

const STEP: Duration = Duration::from_millis(2200);

#[derive(Default)]
struct Live {
    heard: Vec<glib::SignalHandlerId>,
    tick: Option<glib::SourceId>,
}

struct State {
    settings: Settings,
    step: Cell<usize>,
    strip: gtk::Box,
    banner: gtk::Box,
    live: RefCell<Live>,
}

fn clear(row: &gtk::Box) {
    while let Some(child) = row.first_child() {
        row.remove(&child);
    }
}

fn tinted(widget: &impl IsA<gtk::Widget>, sample: &Sample) {
    widget.add_css_class(sample.tint.class());
}

fn icon_of(sample: &Sample) -> gtk::Image {
    let image = crate::icons::image(sample.icon, 14);
    tinted(&image, sample);
    image
}

fn count_of(sample: &Sample) -> Option<gtk::Label> {
    if sample.count.is_empty() {
        return None;
    }
    let label = gtk::Label::builder().label(sample.count).css_classes(["notch-count"]).build();
    tinted(&label, sample);
    Some(label)
}

fn rest_widget() -> gtk::Box {
    let row = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
    row.append(&crate::icons::image(crate::icons::BRANCH, 16));
    let dot = gtk::Box::builder().valign(gtk::Align::Center).css_classes(["tint-info"]).build();
    dot.set_size_request(6, 6);
    dot.add_css_class("guide-dot");
    dot.add_css_class("on");
    row.append(&dot);
    row.append(
        &gtk::Label::builder().label(notch_sample::NEEDS.to_string()).css_classes(["notch-count", "tint-info"]).build(),
    );
    row
}

fn pill(left: &Sample, right: Option<&Sample>) -> gtk::Box {
    let pill = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).css_classes(["notch-pill"]).build();
    if left.tint == notch_sample::Tint::Alert {
        pill.add_css_class("alert");
    }
    pill.append(&icon_of(left));
    if let Some(count) = count_of(left) {
        pill.append(&count);
    }
    let text = format!("{} \u{b7} {}", tr(left.title), tr(left.subtitle));
    pill.append(
        &gtk::Label::builder().label(text).ellipsize(gtk::pango::EllipsizeMode::End).max_width_chars(34).build(),
    );
    if let Some(right) = right {
        pill.append(&icon_of(right));
        if let Some(count) = count_of(right) {
            pill.append(&count);
        }
    }
    pill
}

impl State {
    fn render(&self) {
        let settings = &self.settings;
        let samples = notch_sample::samples(&settings.shown_kinds());
        let bar = notch_sample::bar(settings.widget(), &samples, self.step.get());
        let variant = icon_variants::by_id(&settings.app_icon());

        clear(&self.strip);
        let middle = gtk::Box::builder().hexpand(true).halign(gtk::Align::Center).valign(gtk::Align::Center).build();
        match &bar {
            Bar::Hidden => middle
                .append(&gtk::Label::builder().label(tr("The bar widget is off")).css_classes(["dim-label"]).build()),
            Bar::Rest => middle.append(&rest_widget()),
            Bar::Pill { left, right } => middle.append(&pill(left, *right)),
        }
        self.strip.append(&middle);
        if settings.tray() {
            let icon = if matches!(bar, Bar::Pill { .. } | Bar::Rest) {
                icon_variants::preview_attention(variant)
            } else {
                icon_variants::preview(variant)
            };
            self.strip.append(&gtk::Image::builder().gicon(&icon).pixel_size(18).valign(gtk::Align::Center).build());
        }

        // The banner keeps its place when it is not shown, so that the page does not jump at each step.
        clear(&self.banner);
        let banner = match &bar {
            Bar::Pill { left, .. } if settings.notifications() && left.banner => Some(**left),
            _ => None,
        };
        if let Some(sample) = banner {
            self.banner.append(
                &gtk::Image::builder()
                    .gicon(&icon_variants::preview(variant))
                    .pixel_size(28)
                    .valign(gtk::Align::Center)
                    .build(),
            );
            let words = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(true).build();
            words.append(&gtk::Label::builder().label(tr(sample.title)).xalign(0.0).css_classes(["heading"]).build());
            words.append(
                &gtk::Label::builder()
                    .label(tr(sample.subtitle))
                    .xalign(0.0)
                    .css_classes(["dim-label", "caption"])
                    .build(),
            );
            self.banner.append(&words);
        } else {
            // Same height as a banner, empty.
            self.banner.append(&gtk::Box::builder().height_request(28).build());
        }
        self.banner.set_opacity(if banner.is_some() { 1.0 } else { 0.0 });
    }

    fn start(self: &Rc<Self>) {
        self.stop();
        self.render();
        let mut live = self.live.borrow_mut();
        let settings = self.settings.clone();
        let weak: Weak<State> = Rc::downgrade(self);
        let again = move || {
            if let Some(state) = weak.upgrade() {
                state.render();
            }
        };
        live.heard = vec![
            settings.connect_widget_notify({
                let again = again.clone();
                move |_| again()
            }),
            settings.connect_tray_notify({
                let again = again.clone();
                move |_| again()
            }),
            settings.connect_notifications_notify({
                let again = again.clone();
                move |_| again()
            }),
            settings.connect_activities_notify({
                let again = again.clone();
                move |_| again()
            }),
            settings.connect_activity_kinds_notify({
                let again = again.clone();
                move |_| again()
            }),
            settings.connect_app_icon_notify(move |_| again()),
        ];
        let weak = Rc::downgrade(self);
        live.tick = Some(glib::timeout_add_local(STEP, move || match weak.upgrade() {
            Some(state) => {
                state.step.set(state.step.get().wrapping_add(1));
                state.render();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        }));
    }

    fn stop(&self) {
        let mut live = self.live.borrow_mut();
        for id in live.heard.drain(..) {
            self.settings.disconnect(id);
        }
        if let Some(tick) = live.tick.take() {
            tick.remove();
        }
    }
}

pub fn group(settings: &Settings) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Preview"))
        .description(tr("The bar with the choices below, going through sample activities. The real widget draws them in the font and colours of the bar."))
        .build();
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).build();
    column.update_property(&[gtk::accessible::Property::Label(&tr("Preview of the bar widget"))]);
    let strip = gtk::Box::builder().css_classes(["notch-strip"]).build();
    let banner = gtk::Box::builder().spacing(10).css_classes(["notch-banner"]).build();
    column.append(&strip);
    column.append(&banner);
    group.add(&column);

    let state =
        Rc::new(State { settings: settings.clone(), step: Cell::new(0), strip, banner, live: RefCell::default() });
    column.connect_map({
        let state = state.clone();
        move |_| state.start()
    });
    column.connect_unmap(move |_| state.stop());
    group
}
