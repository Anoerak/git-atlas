//! Looks (PLAN item 20): the colours and the shapes of the app as a choice in Settings. A look is a source for the palette (the
//! Omarchy theme, the system's own greys, or a palette of its own in the format of an Omarchy theme) and a stylesheet loaded above
//! everything else. The ones that come with the app are in `builtin`; one's own are folders in `~/.config/git-atlas/looks/`.

mod builtin;
pub mod user;

use std::cell::RefCell;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gio, glib};

use crate::theme::{self, Sheets, Source};

pub const AUTOMATIC: &str = "automatic";

#[derive(Clone, Debug)]
pub struct Look {
    pub id: String,
    pub name: String,
    pub about: String,
    pub source: Source,
    pub sheets: Sheets,
}

/// The ones that come with the app, then one's own.
pub fn all() -> Vec<Look> {
    let mut looks = builtin::all();
    looks.extend(user::read_all(&user::folder()));
    looks
}

/// The look with this id; Automatic for an empty one and for one that is gone (a deleted folder).
pub fn by_id(id: &str) -> Look {
    let mut looks = all();
    let at = looks.iter().position(|look| look.id == id).unwrap_or(0);
    looks.swap_remove(at)
}

const SETTLE: Duration = Duration::from_millis(150);

thread_local! {
    static WATCH: RefCell<Option<gio::FileMonitor>> = const { RefCell::new(None) };
}

// A look of one's own is read again when its folder changes, so that a stylesheet can be written with the app open.
fn watch(id: &str) {
    let monitor = user::dir_of(id).and_then(|dir| {
        let monitor =
            gio::File::for_path(dir).monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE).ok()?;
        let pending: std::rc::Rc<RefCell<Option<glib::SourceId>>> = std::rc::Rc::default();
        let id = id.to_string();
        monitor.connect_changed(move |_, _, _, _| {
            if let Some(earlier) = pending.borrow_mut().take() {
                earlier.remove();
            }
            let (slot, id) = (pending.clone(), id.clone());
            *pending.borrow_mut() = Some(glib::timeout_add_local_once(SETTLE, move || {
                slot.borrow_mut().take();
                let look = by_id(&id);
                theme::set_look(look.source, look.sheets);
            }));
        });
        Some(monitor)
    });
    WATCH.with(|slot| *slot.borrow_mut() = monitor);
}

/// Puts the look on: its palette and its stylesheet, now.
pub fn apply(id: &str) {
    let look = by_id(id);
    theme::set_look(look.source, look.sheets);
    watch(&look.id);
}

/// Follows the choice in Settings: the saved look now, and again whenever it changes.
pub fn start() {
    let settings = crate::settings::shared();
    apply(&settings.look());
    settings.connect_look_notify(|settings| apply(&settings.look()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_look_is_automatic_and_an_unknown_id_falls_back_to_it() {
        assert_eq!(builtin::all()[0].id, AUTOMATIC);
        assert_eq!(by_id("").id, AUTOMATIC);
        assert_eq!(by_id("user:no-such-folder-anywhere").id, AUTOMATIC);
        assert_eq!(by_id("nord").id, "nord");
    }

    #[test]
    fn a_saved_look_that_came_with_an_earlier_version_and_is_gone_falls_back_to_automatic() {
        for removed in ["gittree", "macos"] {
            assert_eq!(by_id(removed).id, AUTOMATIC, "{removed}");
            assert!(builtin::all().iter().all(|look| look.id != removed));
        }
    }

    #[test]
    fn the_built_in_looks_have_distinct_ids_and_each_a_name_and_a_line() {
        let looks = builtin::all();
        let mut ids: Vec<&str> = looks.iter().map(|look| look.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), looks.len());
        for look in &looks {
            assert!(!look.name.is_empty() && !look.about.is_empty(), "{}", look.id);
        }
    }

    #[test]
    fn the_nord_palette_gives_a_stylesheet_with_its_published_colours() {
        let Source::Palette(text) = &by_id("nord").source else { panic!("a palette") };
        let sheet = theme::stylesheet_of(text).expect("background, foreground and accent are there");
        for value in [
            "--window-bg-color: #2e3440;",
            "--accent-bg-color: #88c0d0;",
            "--success-bg-color: #a3be8c;",
            "--destructive-bg-color: #bf616a;",
        ] {
            assert!(sheet.contains(value), "{value}\n{sheet}");
        }
    }

    #[test]
    fn every_palette_look_gives_a_stylesheet_and_knows_whether_it_is_dark_or_light() {
        let mut light = Vec::new();
        for look in builtin::all() {
            let Source::Palette(text) = &look.source else { continue };
            assert!(theme::stylesheet_of(text).is_some(), "{}", look.id);
            if !theme::palette_is_dark(text) {
                light.push(look.id);
            }
        }
        assert_eq!(light, ["catppuccin-latte"]);
    }

    #[test]
    fn the_desktop_looks_keep_the_system_colours_and_the_dark_sheet_only_adds_to_the_light_one() {
        for id in ["gnome", "fedora", "bazzite", "windows"] {
            let look = by_id(id);
            assert!(matches!(look.source, Source::Plain), "{id}");
            assert!(look.sheets.all.contains("--accent-bg-color"), "{id}");
            assert!(look.sheets.dark.contains("--accent-color"), "{id}");
        }
        // The logo colours the Fedora and Bazzite looks are made of.
        assert!(by_id("fedora").sheets.all.contains("#3c6eb4") && by_id("fedora").sheets.dark.contains("#294172"));
        assert!(by_id("bazzite").sheets.all.contains("#8a2be2") && by_id("bazzite").sheets.all.contains("#0047ab"));
    }

    #[test]
    fn every_built_in_stylesheet_is_balanced() {
        for look in builtin::all() {
            for css in [&look.sheets.all, &look.sheets.dark, &look.sheets.light] {
                assert_eq!(css.matches('{').count(), css.matches('}').count(), "{}", look.id);
            }
        }
    }
}
