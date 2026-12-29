//! Owning and watching a name on the bus, with the closures written here. The ones of gio-rs unwrap the connection, which GIO hands over
//! as NULL to the lost and vanished handlers when the bus itself goes away; that panic is inside a callback that cannot unwind, so the
//! program aborted and left a core dump. These handlers read the names only, and the callers keep their own connection.

use gtk::gio::{self, ffi};
use gtk::glib::{self, translate::*};

pub struct Owner(u32);
pub struct Watcher(u32);

fn text(args: &[glib::Value], at: usize) -> Option<&str> {
    args.get(at)?.get::<&str>().ok()
}

// The first argument of every handler is the connection and is never read.
fn call_with_name(args: &[glib::Value], f: &dyn Fn(&str)) {
    if let Some(name) = text(args, 1) {
        f(name);
    }
}

fn call_with_name_and_owner(args: &[glib::Value], f: &dyn Fn(&str, &str)) {
    if let (Some(name), Some(owner)) = (text(args, 1), text(args, 2)) {
        f(name, owner);
    }
}

fn one_name(f: impl Fn(&str) + 'static) -> glib::Closure {
    glib::Closure::new_local(move |args| {
        call_with_name(args, &f);
        None
    })
}

fn name_and_owner(f: impl Fn(&str, &str) + 'static) -> glib::Closure {
    glib::Closure::new_local(move |args| {
        call_with_name_and_owner(args, &f);
        None
    })
}

pub fn own(
    connection: &gio::DBusConnection,
    name: &str,
    acquired: impl Fn(&str) + 'static,
    lost: impl Fn(&str) + 'static,
) -> Owner {
    // SAFETY: the pointers are valid for the call, and GIO takes its own references to the closures.
    let id = unsafe {
        ffi::g_bus_own_name_on_connection_with_closures(
            connection.to_glib_none().0,
            name.to_glib_none().0,
            gio::BusNameOwnerFlags::NONE.into_glib(),
            one_name(acquired).to_glib_none().0,
            one_name(lost).to_glib_none().0,
        )
    };
    Owner(id)
}

pub fn unown(owner: Owner) {
    // SAFETY: the id came from `own`, and is given back once.
    unsafe { ffi::g_bus_unown_name(owner.0) }
}

pub fn watch(
    connection: &gio::DBusConnection,
    name: &str,
    appeared: impl Fn(&str, &str) + 'static,
    vanished: impl Fn(&str) + 'static,
) -> Watcher {
    // SAFETY: as in `own`.
    let id = unsafe {
        ffi::g_bus_watch_name_on_connection_with_closures(
            connection.to_glib_none().0,
            name.to_glib_none().0,
            gio::BusNameWatcherFlags::NONE.into_glib(),
            name_and_owner(appeared).to_glib_none().0,
            one_name(vanished).to_glib_none().0,
        )
    };
    Watcher(id)
}

pub fn unwatch(watcher: Watcher) {
    // SAFETY: the id came from `watch`, and is given back once.
    unsafe { ffi::g_bus_unwatch_name(watcher.0) }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gtk::prelude::*;

    use super::*;

    // GIO passes no connection to these handlers when the bus itself is gone: the first value is a NULL object.
    fn no_connection() -> glib::Value {
        None::<gio::DBusConnection>.to_value()
    }

    #[test]
    fn a_handler_called_with_no_connection_still_gets_the_name() {
        let seen = RefCell::new(String::new());
        let args = [no_connection(), "org.kde.StatusNotifierItem-1-1".to_value()];
        call_with_name(&args, &|name| *seen.borrow_mut() = name.to_string());
        assert_eq!(*seen.borrow(), "org.kde.StatusNotifierItem-1-1");
    }

    #[test]
    fn the_appeared_handler_gets_the_name_and_the_owner_with_no_connection() {
        let seen = RefCell::new(Vec::new());
        let args = [no_connection(), "org.kde.StatusNotifierWatcher".to_value(), ":1.5".to_value()];
        call_with_name_and_owner(&args, &|name, owner| seen.borrow_mut().push(format!("{name} {owner}")));
        assert_eq!(*seen.borrow(), vec!["org.kde.StatusNotifierWatcher :1.5".to_string()]);
    }

    #[test]
    fn short_or_odd_arguments_are_ignored_instead_of_panicking() {
        let called = RefCell::new(0);
        call_with_name(&[no_connection()], &|_| *called.borrow_mut() += 1);
        call_with_name(&[no_connection(), 5u32.to_value()], &|_| *called.borrow_mut() += 1);
        call_with_name_and_owner(&[no_connection(), "n".to_value()], &|_, _| *called.borrow_mut() += 1);
        assert_eq!(*called.borrow(), 0);
    }
}
