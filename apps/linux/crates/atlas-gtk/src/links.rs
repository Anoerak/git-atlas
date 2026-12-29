//! What a `gitatlas://` link does in the running app. The links are read in `atlas_github::link`; here they are acted on, with the one
//! rule that anything may open a link: a folder is taken only when it is a repository the app has open, or had open when it last ran.

use std::path::{Path, PathBuf};

use adw::prelude::*;
use atlas_github::link::{Link, parse};
use atlas_github::notice_plan::Target;
use gtk::gio;

use crate::notices::route;
use crate::open::{Ctx, canonical};

pub fn handle(ctx: &Ctx, uri: &str) {
    let Some(link) = parse(uri) else {
        eprintln!("git-atlas: a link was not understood and is ignored");
        return;
    };
    match &link {
        Link::Pulls => page(ctx, "go-needs-you"),
        Link::Inbox => page(ctx, "go-inbox"),
        Link::FetchAll => crate::live::fetch_all(),
        Link::Window => show_window(ctx),
        Link::Pull(url) => route::go(ctx, &Target::Pull(url.clone())),
        Link::Changes(path) | Link::Graph(path) => match known(ctx, path) {
            Some(key) => route::go(ctx, &with_folder(&link, &key)),
            None => show_window(ctx),
        },
        // Starts a program on a folder, so a folder that is not one of ours is not even a reason to show a window.
        Link::Editor(path) => {
            if let Some(key) = known(ctx, path) {
                route::go(ctx, &with_folder(&link, &key));
            }
        }
    }
}

fn show_window(ctx: &Ctx) {
    route::any_window(ctx).present();
}

fn page(ctx: &Ctx, action: &str) {
    let window = route::any_window(ctx);
    window.present();
    gio::prelude::ActionGroupExt::activate_action(&window, action, None);
}

// The same request with the folder as the app keys it.
fn with_folder(link: &Link, key: &Path) -> Target {
    let key = key.to_string_lossy().into_owned();
    match link {
        Link::Graph(_) => Target::Graph(key),
        Link::Editor(_) => Target::Editor(key),
        _ => Target::Changes(key),
    }
}

// The folder when it is an absolute path to a repository that is open in a window now, or was in the list kept for the next start.
fn known(ctx: &Ctx, path: &str) -> Option<PathBuf> {
    let path = Path::new(path);
    if !path.is_absolute() {
        return None;
    }
    let key = canonical(path);
    let open = ctx.registry.find(&key).is_some();
    (open || ctx.session.saved().iter().flat_map(|group| &group.paths).any(|saved| canonical(saved) == key))
        .then_some(key)
}
