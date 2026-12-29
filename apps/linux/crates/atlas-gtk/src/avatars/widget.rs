//! A person's circle in the graph: their initials on a colour that stays the same for them, and their Gravatar over it when the
//! setting is on and one loads. The initials stay when it does not.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::person::{AVATAR_COLORS, initials};
use gtk::gdk;
use gtk::prelude::*;

struct Parts {
    root: gtk::Overlay,
    label: gtk::Label,
    picture: gtk::Picture,
    side: i32,
    // The key this circle shows now. Rows are recycled, so a late answer is checked against it.
    wanted: RefCell<String>,
}

#[derive(Clone)]
pub struct Avatar(Rc<Parts>);

impl Avatar {
    pub fn new(side: i32) -> Self {
        let label = gtk::Label::builder().width_request(side).height_request(side).build();
        let picture =
            gtk::Picture::builder().content_fit(gtk::ContentFit::Cover).can_shrink(true).visible(false).build();
        let root =
            gtk::Overlay::builder().child(&label).valign(gtk::Align::Center).overflow(gtk::Overflow::Hidden).build();
        root.add_overlay(&picture);
        root.set_measure_overlay(&picture, false);
        root.add_css_class("avatar");
        let avatar = Self(Rc::new(Parts { root, label, picture, side, wanted: RefCell::default() }));

        // Every circle follows the switch in Settings, and lets go of it when it is destroyed.
        let weak = Rc::downgrade(&avatar.0);
        let id = Cell::new(Some(crate::settings::shared().connect_gravatar_notify(move |_| {
            if let Some(parts) = weak.upgrade() {
                Avatar(parts).refresh();
            }
        })));
        avatar.0.root.connect_destroy(move |_| {
            if let Some(id) = id.take() {
                crate::settings::shared().disconnect(id);
            }
        });
        avatar
    }

    pub fn widget(&self) -> &gtk::Overlay {
        &self.0.root
    }

    /// Shows `name`'s initials on colour number `colour`, and asks for the picture of `key` (empty: none, as for the uncommitted row).
    pub fn set(&self, name: &str, key: &str, colour: usize) {
        let parts = &self.0;
        parts.label.set_label(&initials(name));
        for other in 0..AVATAR_COLORS {
            parts.root.remove_css_class(&format!("avatar-{other}"));
        }
        parts.root.add_css_class(&format!("avatar-{colour}"));
        parts.wanted.replace(key.to_string());
        self.refresh();
    }

    fn refresh(&self) {
        let parts = &self.0;
        parts.picture.set_visible(false);
        parts.picture.set_paintable(None::<&gdk::Paintable>);
        let key = parts.wanted.borrow().clone();
        if key.is_empty() {
            return;
        }
        let weak = Rc::downgrade(&self.0);
        super::shared().picture(&key.clone(), parts.side, move |texture| {
            let (Some(texture), Some(parts)) = (texture, weak.upgrade()) else { return };
            if *parts.wanted.borrow() == key && crate::settings::shared().gravatar() {
                parts.picture.set_paintable(Some(&texture));
                parts.picture.set_visible(true);
            }
        });
    }
}
