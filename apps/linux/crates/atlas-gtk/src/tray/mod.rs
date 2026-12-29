//! The tray icon (L4 step 4.5): a StatusNotifierItem on the session bus, the protocol Plasma, the Omarchy shell, Waybar and the GNOME
//! extension for app indicators speak. It is drawn by gio, with no crate for it: the item and its menu are two objects on the app's
//! own connection, and the icon is announced to whichever watcher is on the bus, now or later. What it says follows the feed.

mod copy;
mod item;
mod menu;
mod view;

use std::cell::{Cell, RefCell};

use adw::prelude::*;
use atlas_github::feed::Feed;
use gtk::gio::{self};
use gtk::glib;

use crate::settings;
use menu::Run;
use view::View;

const WATCHER: &str = "org.kde.StatusNotifierWatcher";

struct Live {
    connection: gio::DBusConnection,
    item: gio::RegistrationId,
    menu: gio::RegistrationId,
    owner: gio::OwnerId,
    watcher: gio::WatcherId,
}

#[derive(Default)]
struct Tray {
    app: RefCell<Option<adw::Application>>,
    view: RefCell<View>,
    revision: Cell<u32>,
    live: RefCell<Option<Live>>,
    connecting: Cell<bool>,
}

impl Default for View {
    fn default() -> Self {
        Self::nothing()
    }
}

thread_local! {
    static TRAY: Tray = Tray::default();
}

fn current() -> View {
    TRAY.with(|tray| tray.view.borrow().clone())
}

/// What a click on an entry of the menu does: an action of the app, with the parameter the shell's widget gives the same action.
fn run(call: Run) {
    let Some(app) = TRAY.with(|tray| tray.app.borrow().clone()) else { return };
    let action = |name: &str, parameter: Option<glib::Variant>| {
        gio::prelude::ActionGroupExt::activate_action(&app, name, parameter.as_ref())
    };
    match call {
        Run::Action(name) => action(name, None),
        Run::Notice(target) => action("notice", Some(target.encode().to_variant())),
        Run::Thread { id, mute } => action("thread-done", Some((id, mute).to_variant())),
        Run::Copy(text) => copy::text(&app, &text),
    }
}

/// Follows the switch in Settings: the icon is there while it is on and the app runs.
pub fn start(app: &adw::Application) {
    TRAY.with(|tray| tray.app.replace(Some(app.clone())));
    settings::shared().connect_tray_notify(|_| sync());
    // The menu says whether a quiet hour is on, so a change of it is a change of what the feed shows.
    settings::shared().connect_quiet_until_notify(|_| crate::feed::poke());
    sync();
}

fn sync() {
    let on = settings::shared().tray();
    let (up, connecting) = TRAY.with(|tray| (tray.live.borrow().is_some(), tray.connecting.get()));
    match (on, up || connecting) {
        (true, false) => bring_up(),
        (false, true) => take_down(),
        _ => {}
    }
}

fn bring_up() {
    TRAY.with(|tray| tray.connecting.set(true));
    gio::bus_get(gio::BusType::Session, gio::Cancellable::NONE, |connection| {
        TRAY.with(|tray| tray.connecting.set(false));
        match connection {
            // Switched off while the bus was being reached.
            Ok(_) if !settings::shared().tray() => {}
            Ok(connection) => publish(connection),
            Err(error) => eprintln!("git-atlas: no tray icon, the session bus is not there: {}", error.message()),
        }
    });
}

fn publish(connection: gio::DBusConnection) {
    let item = item::register(&connection, current, |call| {
        run(Run::Action(if call == item::Call::Pulls { "open-pulls" } else { "open-repository" }))
    });
    let menu = menu::register(&connection, current, || TRAY.with(|tray| tray.revision.get()), run);
    let (item, menu) = match (item, menu) {
        (Ok(item), Ok(menu)) => (item, menu),
        (item, menu) => {
            for error in [item.err(), menu.err()].into_iter().flatten() {
                eprintln!("git-atlas: no tray icon: {}", error.message());
            }
            return;
        }
    };
    let name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    // The watcher may start after the app, and restart: the icon is announced each time it appears, once the name is ours.
    let state = std::rc::Rc::new((Cell::new(false), Cell::new(false), Cell::new(false)));
    let announce = {
        let (state, name) = (state.clone(), name.clone());
        move |connection: &gio::DBusConnection| {
            let (acquired, watcher_up, announced) = (&state.0, &state.1, &state.2);
            if acquired.get() && watcher_up.get() && !announced.replace(true) {
                register_with_watcher(connection, &name);
            }
        }
    };
    let owner = gio::bus_own_name_on_connection(
        &connection,
        &name,
        gio::BusNameOwnerFlags::NONE,
        {
            let (state, announce) = (state.clone(), announce.clone());
            move |connection, _| {
                state.0.set(true);
                announce(&connection);
            }
        },
        |_, name| eprintln!("git-atlas: the tray icon lost its name {name}"),
    );
    let watcher = gio::bus_watch_name_on_connection(
        &connection,
        WATCHER,
        gio::BusNameWatcherFlags::NONE,
        {
            let (state, announce) = (state.clone(), announce.clone());
            move |connection, _, _| {
                state.1.set(true);
                announce(&connection);
            }
        },
        {
            let state = state.clone();
            move |_, _| {
                state.1.set(false);
                state.2.set(false);
            }
        },
    );
    TRAY.with(|tray| tray.live.replace(Some(Live { connection, item, menu, owner, watcher })));
    // The icon starts from what the feed says now.
    crate::feed::tray_now();
}

fn register_with_watcher(connection: &gio::DBusConnection, name: &str) {
    connection.call(
        Some(WATCHER),
        "/StatusNotifierWatcher",
        WATCHER,
        "RegisterStatusNotifierItem",
        Some(&(name,).to_variant()),
        None,
        gio::DBusCallFlags::NONE,
        5000,
        gio::Cancellable::NONE,
        |result| {
            if let Err(error) = result {
                eprintln!("git-atlas: the tray watcher refused the icon: {}", error.message());
            }
        },
    );
}

fn take_down() {
    if let Some(live) = TRAY.with(|tray| tray.live.take()) {
        let _ = live.connection.unregister_object(live.item);
        let _ = live.connection.unregister_object(live.menu);
        gio::bus_unown_name(live.owner);
        gio::bus_unwatch_name(live.watcher);
    }
}

/// The picture of the icon changed on disk (another variant was chosen, or the theme the Omarchy one follows): the host reads it again.
pub fn icon_changed() {
    let Some(connection) = TRAY.with(|tray| tray.live.borrow().as_ref().map(|live| live.connection.clone())) else {
        return;
    };
    for signal in ["NewIcon", "NewAttentionIcon"] {
        let _ = connection.emit_signal(None, item::PATH, "org.kde.StatusNotifierItem", signal, None);
    }
}

/// What the feed says changed: the status, the tooltip and the menu follow it, and the host is told what moved.
pub fn update(feed: &Feed) {
    let mut next = View::from_feed(feed);
    next.quiet = crate::notices::quiet::is_quiet();
    let (before, connection) = TRAY.with(|tray| {
        (tray.view.replace(next.clone()), tray.live.borrow().as_ref().map(|live| live.connection.clone()))
    });
    let Some(connection) = connection else { return };
    let emit = |path: &str, interface: &str, signal: &str, parameters: Option<glib::Variant>| {
        let _ = connection.emit_signal(None, path, interface, signal, parameters.as_ref());
    };
    let kde = "org.kde.StatusNotifierItem";
    if before.status() != next.status() {
        emit(item::PATH, kde, "NewStatus", Some((next.status(),).to_variant()));
    }
    if before.tooltip != next.tooltip {
        emit(item::PATH, kde, "NewToolTip", None);
    }
    if menu::entries(&before) != menu::entries(&next) {
        let revision = TRAY.with(|tray| {
            tray.revision.set(tray.revision.get() + 1);
            tray.revision.get()
        });
        emit(item::MENU_PATH, "com.canonical.dbusmenu", "LayoutUpdated", Some((revision, 0i32).to_variant()));
    }
}
