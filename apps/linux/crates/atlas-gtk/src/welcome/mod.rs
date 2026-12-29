//! The Welcome guide: a short tour of what each part is for, shown on the first start and again from the main menu.

mod steps;

use crate::i18n::tr;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;

use steps::{Step, steps};

thread_local! {
    static OPEN: RefCell<Option<glib::WeakRef<adw::Dialog>>> = const { RefCell::new(None) };
}

fn page(step: &Step, leave: impl Fn(Option<&'static str>) + 'static) -> adw::Clamp {
    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(14)
        .valign(gtk::Align::Center)
        .margin_start(24)
        .margin_end(24)
        .build();
    let icon = crate::icons::image(step.icon, 40);
    icon.add_css_class("accent");
    column.append(&icon);
    column.append(&gtk::Label::builder().label(&step.title).css_classes(["title-2"]).build());
    column.append(
        &gtk::Label::builder()
            .label(&step.text)
            .wrap(true)
            .justify(gtk::Justification::Center)
            .css_classes(["dim-label"])
            .build(),
    );
    if let Some((label, name)) = &step.action {
        let button =
            gtk::Button::builder().label(label.as_str()).halign(gtk::Align::Center).css_classes(["pill"]).build();
        let name = *name;
        button.connect_clicked(move |_| leave(Some(name)));
        column.append(&button);
    }
    // The text keeps to a column of its own width, centred, however wide the dialog is.
    adw::Clamp::builder().maximum_size(430).tightening_threshold(430).child(&column).build()
}

// One dot for each page, the shown one filled. Boxes with a class, not a widget of the toolkit's, so they follow the look.
fn dots(count: usize) -> (gtk::Box, Vec<gtk::Box>) {
    let row = gtk::Box::builder().spacing(8).halign(gtk::Align::Center).valign(gtk::Align::Center).build();
    let all: Vec<gtk::Box> = (0..count).map(|_| gtk::Box::builder().css_classes(["guide-dot"]).build()).collect();
    for dot in &all {
        row.append(dot);
    }
    (row, all)
}

/// Opens the guide over `parent`; one that is already open stays the only one. With `mark_seen` (the first start) closing it, however
/// it closes, records that it was shown; opened by hand it leaves that record as it is.
pub fn present(parent: &impl IsA<gtk::Widget>, mark_seen: bool) {
    if OPEN.with(|open| open.borrow().as_ref().and_then(glib::WeakRef::upgrade)).is_some() {
        return;
    }
    let dialog = adw::Dialog::builder().title(tr("Welcome")).content_width(520).content_height(440).build();
    // A stack shows one page at rest, so no part of a neighbour can show beside it, whatever the size of the text or of the screen.
    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::SlideLeftRight)
        .transition_duration(180)
        .vexpand(true)
        .hexpand(true)
        .build();
    // A button of a step closes the guide and then goes, since the page behind it changes as the guide closes.
    let after: Rc<RefCell<Option<&'static str>>> = Rc::default();
    let leave = {
        let (dialog, after) = (dialog.clone(), after.clone());
        move |action: Option<&'static str>| {
            *after.borrow_mut() = action;
            dialog.close();
        }
    };
    let all = steps();
    for (index, step) in all.iter().enumerate() {
        stack.add_named(&page(step, leave.clone()), Some(&index.to_string()));
    }
    let skip = gtk::Button::builder()
        .label(tr("Skip"))
        .css_classes(["flat"])
        .halign(gtk::Align::End)
        .margin_top(8)
        .margin_end(8)
        .build();
    let back = gtk::Button::builder().label(tr("Back")).build();
    let next = gtk::Button::builder().label(tr("Next")).css_classes(["suggested-action"]).build();
    let (dots, marks) = dots(all.len());
    let bar = gtk::CenterBox::builder().margin_start(16).margin_end(16).margin_bottom(16).build();
    bar.set_start_widget(Some(&back));
    bar.set_center_widget(Some(&dots));
    bar.set_end_widget(Some(&next));
    let content = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    content.append(&skip);
    content.append(&stack);
    content.append(&bar);
    dialog.set_child(Some(&content));
    dialog.set_default_widget(Some(&next));
    // Return turns the page; the first focusable widget would be Skip.
    dialog.set_focus(Some(&next));

    let last = all.len() - 1;
    let at = Rc::new(Cell::new(0usize));
    let show = {
        let (stack, back, next, at) = (stack.clone(), back.clone(), next.clone(), at.clone());
        move || {
            let here = at.get();
            stack.set_visible_child_name(&here.to_string());
            for (index, mark) in marks.iter().enumerate() {
                if index == here {
                    mark.add_css_class("on");
                } else {
                    mark.remove_css_class("on");
                }
            }
            back.set_sensitive(here > 0);
            back.set_opacity(if here > 0 { 1.0 } else { 0.0 });
            next.set_label(&if here >= last { tr("Get started") } else { tr("Next") });
        }
    };
    show();
    back.connect_clicked({
        let (at, show) = (at.clone(), show.clone());
        move |_| {
            at.set(at.get().saturating_sub(1));
            show();
        }
    });
    next.connect_clicked({
        let (at, dialog) = (at.clone(), dialog.clone());
        move |_| {
            if at.get() >= last {
                dialog.close();
            } else {
                at.set(at.get() + 1);
                show();
            }
        }
    });
    skip.connect_clicked({
        let dialog = dialog.clone();
        move |_| {
            dialog.close();
        }
    });
    let anchor = parent.clone().upcast::<gtk::Widget>();
    dialog.connect_closed(move |_| {
        OPEN.with(|open| *open.borrow_mut() = None);
        let prefs = crate::settings::shared();
        if mark_seen && !prefs.guide_seen() {
            prefs.set_guide_seen(true);
            if let Err(error) = prefs.save() {
                eprintln!("git-atlas: the settings were not saved: {error}");
            }
        }
        if let Some(name) = after.borrow_mut().take() {
            let _ = anchor.activate_action(name, None);
        }
    });
    OPEN.with(|open| *open.borrow_mut() = Some(dialog.downgrade()));
    dialog.present(Some(parent));
}

/// The first start: the guide opens over the first window, once. A start that shows no window (the background one) waits for the
/// first window that is shown.
pub fn first_run(window: &impl IsA<gtk::Widget>) {
    if crate::settings::shared().guide_seen() {
        return;
    }
    let window = window.clone().upcast::<gtk::Widget>();
    glib::idle_add_local_once(move || present(&window, true));
}
