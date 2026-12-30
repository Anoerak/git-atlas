//! Where Omarchy keeps the current theme, and how to learn that it changed.
//!
//! `omarchy-theme-set` replaces `current/theme` (remove, then rename a staged folder), then writes `current/theme.generation`
//! and `current/theme.name`. The generation file is the signal: when it changes the new folder is complete.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gio, glib};

use super::palette::Palette;

const SETTLE: Duration = Duration::from_millis(120);

pub fn current_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state/omarchy/current"))
}

pub fn read(current: &Path) -> Option<Palette> {
    let folder = current.join("theme");
    let text = std::fs::read_to_string(folder.join("colors.toml")).ok()?;
    Some(Palette::parse(&text, folder.join("light.mode").exists()))
}

/// Calls `changed` once after a burst of writes to the generation file. The monitor must be kept alive.
pub fn watch(current: &Path, changed: impl Fn() + 'static) -> Option<gio::FileMonitor> {
    let monitor =
        gio::File::for_path(current).monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE).ok()?;
    let pending: Rc<RefCell<Option<glib::SourceId>>> = Rc::default();
    let changed = Rc::new(changed);
    monitor.connect_changed(move |_, file, _, _| {
        if file.basename().is_none_or(|name| name.as_os_str() != "theme.generation") {
            return;
        }
        if let Some(earlier) = pending.borrow_mut().take() {
            earlier.remove();
        }
        let (slot, changed) = (pending.clone(), changed.clone());
        let id = glib::timeout_add_local_once(SETTLE, move || {
            slot.borrow_mut().take();
            changed();
        });
        *pending.borrow_mut() = Some(id);
    });
    Some(monitor)
}
