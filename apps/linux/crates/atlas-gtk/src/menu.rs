//! The context menu of a row: a right click opens it where the pointer is, Menu or Shift+F10 on the highlighted row opens it at the
//! row. The items carry what to run, so a menu is built when it opens and nothing has to be kept up to date between two openings.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

pub struct Item {
    label: String,
    enabled: bool,
    run: Rc<dyn Fn()>,
}

impl Item {
    pub fn new(label: impl Into<String>, run: impl Fn() + 'static) -> Self {
        Item { label: label.into(), enabled: true, run: Rc::new(run) }
    }

    /// An item that is shown and cannot be used, so that the menu keeps the same shape for every row.
    pub fn when(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

pub enum Entry {
    Item(Item),
    /// Items under one label, for the three kinds of reset or a list of branches. With no items the entry is left out.
    Sub(String, Vec<Item>),
}

impl From<Item> for Entry {
    fn from(item: Item) -> Self {
        Entry::Item(item)
    }
}

/// Groups of entries, with a line between the groups.
pub type Sections = Vec<Vec<Entry>>;

// What was chosen waits here until the menu has closed and the keyboard is back where it was: a question that opens at once would
// remember the menu's own item as the place to return to, and the keyboard would land on the first row of the window afterwards.
type Chosen = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

struct Built {
    menu: gio::Menu,
    group: gio::SimpleActionGroup,
    count: usize,
    chosen: Chosen,
}

impl Built {
    fn add(&mut self, into: &gio::Menu, item: Item) {
        let name = format!("item{}", self.count);
        self.count += 1;
        into.append(Some(&item.label), Some(&format!("menu.{name}")));
        let action = gio::SimpleAction::new(&name, None);
        action.set_enabled(item.enabled);
        let (run, chosen) = (item.run, self.chosen.clone());
        action.connect_activate(move |_, _| {
            chosen.replace(Some(run.clone()));
        });
        self.group.add_action(&action);
    }
}

/// Opens the menu on `parent`: at `at` for a click, or along the left edge of the parent for a key.
pub fn show(parent: &impl IsA<gtk::Widget>, sections: Sections, at: Option<(f64, f64)>) {
    let previous: Option<glib::WeakRef<gtk::Widget>> =
        parent.root().and_then(|root| root.focus()).map(|widget| widget.downgrade());
    let mut built =
        Built { menu: gio::Menu::new(), group: gio::SimpleActionGroup::new(), count: 0, chosen: Rc::default() };
    for section in sections {
        let part = gio::Menu::new();
        for entry in section {
            match entry {
                Entry::Item(item) => built.add(&part, item),
                Entry::Sub(_, items) if items.is_empty() => {}
                Entry::Sub(label, items) => {
                    let sub = gio::Menu::new();
                    for item in items {
                        built.add(&sub, item);
                    }
                    part.append_submenu(Some(&label), &sub);
                }
            }
        }
        built.menu.append_section(None, &part);
    }
    let popover = gtk::PopoverMenu::from_model(Some(&built.menu));
    popover.insert_action_group("menu", Some(&built.group));
    popover.set_parent(parent);
    popover.set_has_arrow(false);
    let area = match at {
        Some((x, y)) => gdk::Rectangle::new(x as i32, y as i32, 1, 1),
        // Below the row, so that the row stays in view.
        None => gdk::Rectangle::new(0, 0, parent.width().max(1), parent.height().max(1)),
    };
    popover.set_pointing_to(Some(&area));
    let chosen = built.chosen.clone();
    popover.connect_closed(move |popover| {
        // The menu reports that it closed before the item it closed for reports its action, so what was chosen is read after both.
        let (popover, previous, chosen) = (popover.clone(), previous.clone(), chosen.clone());
        glib::idle_add_local_once(move || {
            popover.unparent();
            if let Some(widget) = previous.and_then(|weak| weak.upgrade()) {
                widget.grab_focus();
            }
            if let Some(run) = chosen.take() {
                run();
            }
        });
    });
    popover.popup();
}

/// A right click on `widget`, with where it was pressed.
pub fn on_right_click(widget: &impl IsA<gtk::Widget>, f: impl Fn(f64, f64) + 'static) {
    let click = gtk::GestureClick::builder().button(3).build();
    click.connect_pressed(move |gesture, _, x, y| {
        gesture.set_state(gtk::EventSequenceState::Claimed);
        f(x, y);
    });
    widget.add_controller(click);
}

/// Menu or Shift+F10 while the keyboard is in `widget`.
pub fn on_menu_key(widget: &impl IsA<gtk::Widget>, f: impl Fn() + 'static) {
    let keys = gtk::ShortcutController::new();
    let trigger = gtk::ShortcutTrigger::parse_string("Menu|<Shift>F10");
    let action = gtk::CallbackAction::new(move |_, _| {
        f();
        glib::Propagation::Stop
    });
    keys.add_shortcut(gtk::Shortcut::new(trigger, Some(action)));
    widget.add_controller(keys);
}

/// The row of a list that is highlighted: the widget a list view makes around each line carries the selected state.
pub fn selected_row(list: &gtk::ListView) -> Option<gtk::Widget> {
    let mut child = list.first_child();
    while let Some(row) = child {
        if row.state_flags().contains(gtk::StateFlags::SELECTED) {
            return Some(row);
        }
        child = row.next_sibling();
    }
    None
}

/// Puts text on the clipboard of the widget's display.
pub fn copy(widget: &impl IsA<gtk::Widget>, text: &str) {
    widget.clipboard().set_text(text);
}
