//! Pictures for the people in the graph, while the setting is on: Gravatar by the hash of the author's address, or GitHub by the
//! account number in a noreply address. What goes out is that hash or number and the size. The address itself never leaves.

mod cache;
mod fetch;
mod widget;

pub use widget::Avatar;

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use atlas_core::gravatar::{GITHUB_PICTURE_BASE, GRAVATAR_BASE, author_picture_url, loopback_base};
use gtk::prelude::*;
use gtk::{gdk, glib};

use cache::{Cache, Lookup, Outcome};
use fetch::{Fetched, fetch, session};

// Both services size the picture to what was asked for; a bigger one is not from them, so it is not shown.
const MAX_SIDE: i32 = 1024;
// Asked for at three times the circle, so that it stays sharp on a scaled screen.
const SIZE_FACTOR: i32 = 3;

pub struct Avatars {
    gravatar: String,
    github: String,
    // Made with the first lookup: while the setting is off nothing here touches the network.
    session: OnceCell<soup::Session>,
    cache: RefCell<Cache<gdk::Texture>>,
}

thread_local! {
    static SHARED: Rc<Avatars> = Rc::new(Avatars::new());
}

pub fn shared() -> Rc<Avatars> {
    SHARED.with(Rc::clone)
}

// A debug build can send the lookups to a stand-in server on this machine, as the macOS app does.
fn bases() -> (String, String) {
    if cfg!(debug_assertions)
        && let Some(base) = std::env::var("GITATLAS_AVATAR_BASE").ok().and_then(|text| loopback_base(&text))
    {
        let github = format!("{base}github-");
        return (base, github);
    }
    (GRAVATAR_BASE.to_string(), GITHUB_PICTURE_BASE.to_string())
}

fn decode(bytes: &glib::Bytes) -> Option<gdk::Texture> {
    let texture = gdk::Texture::from_bytes(bytes).ok()?;
    (texture.width() <= MAX_SIDE && texture.height() <= MAX_SIDE).then_some(texture)
}

impl Avatars {
    fn new() -> Self {
        let (gravatar, github) = bases();
        Avatars { gravatar, github, session: OnceCell::new(), cache: RefCell::default() }
    }

    /// The picture for `key` (the one a graph row carries) for a circle `side` wide, or None when there is none, the key is not
    /// one, or the setting is off. `done` may run at once, from the cache, or later when the lookup ends.
    pub fn picture(self: &Rc<Self>, key: &str, side: i32, done: impl FnOnce(Option<gdk::Texture>) + 'static) {
        if !crate::settings::shared().gravatar() {
            return done(None);
        }
        let size = (side * SIZE_FACTOR) as u32;
        let Some(url) = author_picture_url(key, size, &self.gravatar, &self.github) else { return done(None) };
        let lookup = self.cache.borrow().lookup(&url, Instant::now());
        match lookup {
            Lookup::Found(texture) => done(Some(texture)),
            Lookup::Absent => done(None),
            Lookup::Wait => self.cache.borrow_mut().wait(&url, Box::new(done)),
            Lookup::Start => {
                self.cache.borrow_mut().start(&url, Box::new(done));
                self.request(url);
            }
        }
    }

    fn request(self: &Rc<Self>, url: String) {
        let this = self.clone();
        glib::spawn_future_local(async move {
            let session = this.session.get_or_init(session).clone();
            let outcome = match fetch(&session, &url).await {
                Fetched::Image(bytes) => decode(&bytes).map_or(Outcome::Missing, Outcome::Found),
                Fetched::Missing => Outcome::Missing,
                Fetched::Failed => Outcome::Failed,
            };
            let found = if let Outcome::Found(texture) = &outcome { Some(texture.clone()) } else { None };
            // The cache is let go of before anyone is told: what they do may ask for another picture.
            let waiting = this.cache.borrow_mut().finish(&url, outcome, Instant::now());
            for done in waiting {
                done(found.clone());
            }
        });
    }
}
