//! The feed the Omarchy shell reads (L4 step 1): `feed.json` in the state folder, written when what it says changes (at most once a
//! second), every minute as a heartbeat, and a last time with `running: false` when the app quits. A thread of its own does the writing,
//! in the order the texts were made, so that an older one never lands over a newer one.

use std::cell::{Cell, RefCell};
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use adw::prelude::*;
use atlas_github::feed::Feed;
use atlas_github::feed_build::{FeedInput, make_feed};
use atlas_github::feed_write::write_feed;
use gtk::glib;

use crate::github::{self, State};
use crate::{activities, inbox, live, pulls, session, settings};

const HEARTBEAT_SECONDS: u32 = 60;
const SETTLE: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Feeder {
    last: RefCell<Option<Feed>>,
    scheduled: Cell<bool>,
    writer: RefCell<Option<(Sender<String>, JoinHandle<()>)>>,
}

thread_local! {
    static FEEDER: Feeder = Feeder::default();
}

fn current(running: bool) -> Feed {
    let (signed_in, login) = match github::session().state() {
        State::SignedIn(account) => (true, Some(account.info.login)),
        _ => (false, None),
    };
    let sections = pulls::shared().sections();
    let inbox = inbox::shared().counted();
    let (held, kinds) = (activities::held(), settings::shared().shown_kinds());
    let mut feed = live::with_repos(|repos| {
        make_feed(&FeedInput {
            running,
            signed_in,
            login: login.as_deref(),
            sections: sections.as_deref(),
            inbox: &inbox,
            repos,
            held: &held,
            kinds: &kinds,
            now_ms: glib::real_time() / 1000,
        })
    });
    feed.widget = settings::shared().widget();
    feed
}

impl Feeder {
    // The thread starts with the first text. A file that cannot be written is said once, not at every beat.
    fn send(&self, feed: &Feed) {
        let mut writer = self.writer.borrow_mut();
        let (sender, _) = writer.get_or_insert_with(|| {
            let path = session::state_dir().join("feed.json");
            let (sender, receiver) = mpsc::channel::<String>();
            let handle = std::thread::Builder::new()
                .name("feed".into())
                .spawn(move || {
                    let mut said = false;
                    for text in receiver {
                        if let Err(error) = write_feed(&path, &text)
                            && !said
                        {
                            said = true;
                            eprintln!("git-atlas: the feed {} could not be written: {error}", path.display());
                        }
                    }
                })
                .expect("a thread for the feed");
            (sender, handle)
        });
        let _ = sender.send(feed.encode());
    }
}

fn write(force: bool) {
    let feed = current(true);
    FEEDER.with(|feeder| {
        if !force && feeder.last.borrow().as_ref().is_some_and(|last| last.same_content(&feed)) {
            return;
        }
        crate::tray::update(&feed);
        feeder.send(&feed);
        feeder.last.replace(Some(feed));
    });
}

/// The tray icon has just been put up: it is told what the feed says now.
pub fn tray_now() {
    crate::tray::update(&current(true));
}

/// Something the feed says may have changed: it is looked at once things have settled.
pub fn poke() {
    FEEDER.with(|feeder| {
        if feeder.scheduled.replace(true) {
            return;
        }
        glib::timeout_add_local_once(SETTLE, || {
            FEEDER.with(|feeder| feeder.scheduled.set(false));
            write(false);
        });
    });
}

// The last text says the app is gone; the thread is given time to put it down before the process ends.
fn finish() {
    let feed = current(false);
    FEEDER.with(|feeder| {
        feeder.send(&feed);
        if let Some((sender, handle)) = feeder.writer.take() {
            drop(sender);
            let _ = handle.join();
        }
    });
}

pub fn start(app: &adw::Application) {
    pulls::shared().connect(poke);
    inbox::shared().connect(poke);
    github::session().connect(|_| poke());
    settings::shared().connect_widget_notify(|_| poke());
    glib::timeout_add_seconds_local(HEARTBEAT_SECONDS, || {
        write(true);
        glib::ControlFlow::Continue
    });
    app.connect_shutdown(|_| finish());
    poke();
}
