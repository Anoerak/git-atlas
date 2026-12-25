//! The three buttons of the header bar that move commits between the repository and its remotes: Fetch, Pull and Push. Pull shows how many
//! commits are behind and Push how many are ahead; while one runs, its icon is a spinner and the other two are dimmed. Each button has its
//! word beside the icon; a narrow window folds the words and keeps the icons.

use adw::prelude::*;

use crate::i18n::{tr, tr_nf};
use crate::icons;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Fetch,
    Pull,
    Push,
}

impl Kind {
    /// The first word of what the user did, for a failure: "Could not pull".
    pub fn verb(self) -> &'static str {
        match self {
            Kind::Fetch => "fetch",
            Kind::Pull => "pull",
            Kind::Push => "push",
        }
    }
}

/// What the buttons show for the repository in view.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct State {
    pub ahead: u32,
    pub behind: u32,
    pub running: Option<Kind>,
}

struct Part {
    button: gtk::Button,
    icon: gtk::Stack,
    word: gtk::Label,
    count: gtk::Label,
}

impl Part {
    fn new(icon: &str, title: &str, action: &str) -> Self {
        let stack = gtk::Stack::new();
        stack.add_named(&gtk::Image::from_icon_name(icon), Some("icon"));
        stack.add_named(&adw::Spinner::new(), Some("busy"));
        let word = gtk::Label::new(Some(title));
        let count = gtk::Label::builder().visible(false).css_classes(["numeric"]).build();
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        content.append(&stack);
        content.append(&word);
        content.append(&count);
        let button = gtk::Button::builder().child(&content).action_name(action).build();
        // The name stays when the word is folded away.
        button.update_property(&[gtk::accessible::Property::Label(title)]);
        Part { button, icon: stack, word, count }
    }

    fn set(&self, number: u32, busy: bool, locked: bool) {
        self.count.set_visible(number > 0);
        self.count.set_label(&number.to_string());
        self.icon.set_visible_child_name(if busy { "busy" } else { "icon" });
        // The one that runs stays as it is, with its spinner; pressing it again only says that it is busy.
        self.button.set_sensitive(!locked || busy);
    }
}

pub struct RemoteBar {
    root: gtk::Box,
    fetch: Part,
    pull: Part,
    push: Part,
}

impl RemoteBar {
    pub fn new() -> Self {
        let (fetch, pull, push) = (Part::new(icons::FETCH, &tr("Fetch"), "win.fetch"), Part::new(icons::PULL, &tr("Pull"), "win.pull"), Part::new(icons::PUSH, &tr("Push"), "win.push"));
        let root = gtk::Box::builder().css_classes(["linked"]).visible(false).build();
        for part in [&fetch, &pull, &push] {
            root.append(&part.button);
        }
        fetch.button.set_tooltip_text(Some(&tr("Fetch every remote and drop the remote branches deleted there (Ctrl+Shift+F)")));
        RemoteBar { root, fetch, pull, push }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// The words beside the icons, for a narrow window to fold.
    pub fn words(&self) -> [&gtk::Label; 3] {
        [&self.fetch.word, &self.pull.word, &self.push.word]
    }

    /// `None` hides the buttons: no repository is shown, or a page that is not one of its own.
    pub fn set(&self, state: Option<State>) {
        let Some(state) = state else { return self.root.set_visible(false) };
        self.root.set_visible(true);
        let locked = state.running.is_some();
        self.fetch.set(0, state.running == Some(Kind::Fetch), locked);
        self.pull.set(state.behind, state.running == Some(Kind::Pull), locked);
        self.push.set(state.ahead, state.running == Some(Kind::Push), locked);
        let pull = match state.behind {
            0 => tr("Pull the current branch from its upstream (Ctrl+Shift+L)"),
            n => tr_nf!(
                "Pull the current branch from its upstream: {count} commit behind (Ctrl+Shift+L)",
                "Pull the current branch from its upstream: {count} commits behind (Ctrl+Shift+L)",
                n
            ),
        };
        let push = match state.ahead {
            0 => tr("Push the current branch, or publish it if it has no upstream (Ctrl+Shift+P)"),
            n => tr_nf!(
                "Push the current branch, or publish it if it has no upstream: {count} commit ahead (Ctrl+Shift+P)",
                "Push the current branch, or publish it if it has no upstream: {count} commits ahead (Ctrl+Shift+P)",
                n
            ),
        };
        self.pull.button.set_tooltip_text(Some(&pull));
        self.push.button.set_tooltip_text(Some(&push));
    }
}
