//! The Settings window as the macOS app draws it: a sidebar of panes on the left and the chosen pane on the right. The panes are in `panes`.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, glib};

use super::panes::{self, Pane};
use super::rows::Persist;
use crate::i18n::{tr, tr_f};
use crate::icons;

thread_local! {
    static OPEN: RefCell<Option<glib::WeakRef<adw::Dialog>>> = const { RefCell::new(None) };
}

// Narrower than this the sidebar and the pane take turns on the screen.
const FOLD_AT: &str = "max-width: 500sp";

fn sidebar_row(pane: &Pane) -> gtk::ListBoxRow {
    let line = gtk::Box::builder().spacing(10).margin_top(8).margin_bottom(8).margin_start(4).margin_end(4).build();
    line.append(&icons::image(pane.icon, 16));
    line.append(&gtk::Label::builder().label(tr(pane.title)).xalign(0.0).build());
    gtk::ListBoxRow::builder().child(&line).build()
}

// Tab goes between the sidebar and the pane, and the arrows between the rows. A list box makes every row a stop of its own, so the
// keys are taken here: from the sidebar into the pane, and from the first or last widget of the pane back to the chosen row.
fn tab_between(dialog: &adw::Dialog, list: &gtk::ListBox, stack: &gtk::Stack) -> gtk::EventControllerKey {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let (dialog, list, stack) = (dialog.downgrade(), list.clone(), stack.clone());
    keys.connect_key_pressed(move |_, key, _, state| {
        // A keyboard gives ISO_Left_Tab for Shift+Tab; a virtual one may give Tab with Shift held.
        let forward = match key {
            gdk::Key::Tab => !state.contains(gdk::ModifierType::SHIFT_MASK),
            gdk::Key::ISO_Left_Tab => false,
            _ => return glib::Propagation::Proceed,
        };
        let Some(focus) = dialog.upgrade().and_then(|dialog| dialog.focus()) else { return glib::Propagation::Proceed };
        // An open menu or colour chooser keeps its own keys.
        if focus.ancestor(gtk::Popover::static_type()).is_some() {
            return glib::Propagation::Proceed;
        }
        if focus.is_ancestor(&list) {
            if forward {
                stack.child_focus(gtk::DirectionType::TabForward);
            }
            return glib::Propagation::Stop;
        }
        if focus.is_ancestor(&stack) {
            let direction = if forward { gtk::DirectionType::TabForward } else { gtk::DirectionType::TabBackward };
            if !stack.child_focus(direction)
                && let Some(row) = list.selected_row()
            {
                row.grab_focus();
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    keys
}

/// Opens the window over `parent`; one that is already open stays the only one.
pub fn present(parent: &impl IsA<gtk::Widget>) {
    if OPEN.with(|open| open.borrow().as_ref().and_then(glib::WeakRef::upgrade)).is_some() {
        return;
    }
    let dialog = adw::Dialog::builder()
        .title(tr("Settings"))
        .content_width(760)
        .content_height(640)
        .width_request(360)
        .height_request(300)
        .build();
    let toasts = adw::ToastOverlay::new();
    let persist: Persist = {
        let toasts = toasts.downgrade();
        Rc::new(move || {
            if let Err(message) = super::shared().save()
                && let Some(toasts) = toasts.upgrade()
            {
                toasts.add_toast(adw::Toast::new(&tr_f!(
                    "Not saved ({message}). It holds until you quit.",
                    message = message
                )));
            }
        })
    };
    let panes = panes::all(&dialog, &super::shared(), &persist);

    let list = gtk::ListBox::builder().css_classes(["navigation-sidebar"]).build();
    let stack = gtk::Stack::builder().vexpand(true).build();
    for pane in &panes {
        stack.add_named(&pane.page, Some(pane.title));
        list.append(&sidebar_row(pane));
    }
    let side = adw::ToolbarView::new();
    side.add_top_bar(&adw::HeaderBar::new());
    side.set_content(Some(
        &gtk::ScrolledWindow::builder().child(&list).hscrollbar_policy(gtk::PolicyType::Never).build(),
    ));
    let body = adw::ToolbarView::new();
    body.add_top_bar(&adw::HeaderBar::new());
    body.set_content(Some(&stack));
    let sidebar_page = adw::NavigationPage::builder().title(tr("Settings")).child(&side).build();
    let pane_page = adw::NavigationPage::builder().title(tr(panes[0].title)).child(&body).build();
    let split = adw::NavigationSplitView::builder()
        .sidebar(&sidebar_page)
        .content(&pane_page)
        .min_sidebar_width(170.0)
        .max_sidebar_width(210.0)
        .sidebar_width_fraction(0.26)
        .build();
    if let Ok(condition) = adw::BreakpointCondition::parse(FOLD_AT) {
        let breakpoint = adw::Breakpoint::new(condition);
        breakpoint.add_setter(&split, "collapsed", Some(&true.to_value()));
        dialog.add_breakpoint(breakpoint);
    }

    // The arrows switch the pane at once, as they do on macOS. Folded, a press or Return also takes the pane to the screen.
    let titles: Vec<&'static str> = panes.iter().map(|pane| pane.title).collect();
    list.connect_row_selected({
        let (stack, pane_page) = (stack.clone(), pane_page.clone());
        move |_, row| {
            if let Some(title) = row.and_then(|row| titles.get(row.index() as usize)) {
                stack.set_visible_child_name(title);
                pane_page.set_title(&tr(title));
            }
        }
    });
    list.connect_row_activated({
        let split = split.clone();
        move |_, _| split.set_show_content(true)
    });
    split.add_controller(tab_between(&dialog, &list, &stack));
    if let Some(first) = list.row_at_index(0) {
        list.select_row(Some(&first));
        dialog.set_focus(Some(&first));
    }

    toasts.set_child(Some(&split));
    dialog.set_child(Some(&toasts));
    dialog.connect_closed(|_| OPEN.with(|open| *open.borrow_mut() = None));
    OPEN.with(|open| *open.borrow_mut() = Some(dialog.downgrade()));
    dialog.present(Some(parent));
}
