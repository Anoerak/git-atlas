//! The pull requests and the inbox, as a page of a repository window: the filter bar and the table, the inspector and the conversation,
//! and a status line for the header that starts with the counts. The lists and the inbox are rows of the window's sidebar, which also
//! carries their counts. The pull requests themselves are read by the model, one for the process.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_github::attention::summarize_pulls;
use atlas_github::pull_request::PullRequest;
use atlas_github::repo_names::repo_labels;
use atlas_github::scopes::{PullsScope, all_pulls, count, groups};
use atlas_github::sections::SectionMap;
use gtk::{gio, glib};

use super::filter_bar::FilterBar;
use super::model::{Model, SAML_NOTE};
use super::rows::{Order, Sort, flatten};
use super::status::{Tone, plan};
use super::table::{Callbacks, PullTable};
use crate::conversation::Dock;
use crate::github::{self, State};
use crate::i18n::{n_, tr, tr_f};
use crate::icons;
use crate::inbox::{self, InboxPage};
use crate::open::{Ctx, open};
use crate::panels::Panel;
use crate::poll::now_secs;
use crate::pull_detail::{self, Inspector, Subject};
use crate::sidebar::{Place, Sidebar};

const PULL_HINT: &str = n_("Select a pull request to see its details here.");
const THREAD_HINT: &str = n_("Select a notification to read it here.");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Offer {
    Nothing,
    SignIn,
    TryAgain,
    // The token needs authorising for an organisation's single sign-on.
    Sso,
}

pub struct Parts {
    // The window that holds the page.
    window: adw::ApplicationWindow,
    ctx: Ctx,
    sidebar: Sidebar,
    // Whether the page is on screen. Off screen it keeps the counts of the sidebar and nothing else.
    active: Cell<bool>,
    model: Model,
    inbox_model: inbox::model::Model,
    inbox: InboxPage,
    // The pull request lists, or the inbox.
    body: gtk::Stack,
    // The inspector right of the table or the inbox.
    inspector: Inspector,
    // The conversation under the table of the pull requests or the inbox.
    dock: Dock,
    inbox_open: Cell<bool>,
    stack: gtk::Stack,
    message: adw::StatusPage,
    action: gtk::Button,
    offer: Cell<Offer>,
    // The status line of the header: the counts, then what a narrow window drops, when the list was read and from where.
    status: gtk::Box,
    core: gtk::Box,
    tail: gtk::Box,
    // The inspector right of the table or the inbox.
    details: adw::OverlaySplitView,
    details_toggle: gtk::ToggleButton,
    convo_toggle: gtk::ToggleButton,
    bar: FilterBar,
    table: PullTable,
    pages: gtk::Stack,
    none: adw::StatusPage,
    note: gtk::Label,
    sso: gtk::Button,
    refresh: gtk::Button,
    scope: Cell<PullsScope>,
    order: Cell<Order>,
    collapsed: RefCell<HashSet<String>>,
}

#[derive(Clone)]
pub struct PullsPage(Rc<Parts>);

type Slot = Rc<RefCell<Weak<Parts>>>;

fn with(slot: &Slot, run: impl FnOnce(&PullsPage)) {
    if let Some(parts) = slot.borrow().upgrade() {
        run(&PullsPage(parts));
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn none_text(scope: PullsScope, filtering: bool) -> (&'static str, &'static str) {
    if filtering {
        return (n_("Nothing matches"), n_("Clear the filters to see more."));
    }
    match scope {
        PullsScope::NeedsYou => {
            (n_("Nothing needs you"), n_("No review is asked of you and none of your pull requests needs attention."))
        }
        PullsScope::Mine => (n_("No pull requests of yours"), n_("The open ones you wrote show here.")),
        PullsScope::Drafts => (n_("No drafts"), n_("Your pull requests that are drafts show here.")),
        PullsScope::AllOpen => (n_("No open pull requests"), ""),
    }
}

impl PullsPage {
    pub fn new(ctx: &Ctx, window: &adw::ApplicationWindow, sidebar: &Sidebar) -> Self {
        let slot: Slot = Rc::default();
        let model = super::model::shared();
        let (message, action) = (
            adw::StatusPage::builder().vexpand(true).build(),
            gtk::Button::builder().halign(gtk::Align::Center).css_classes(["pill", "suggested-action"]).build(),
        );
        message.set_child(Some(&action));
        let inbox = InboxPage::new();
        let inbox_model = inbox::shared();
        let changed: Rc<dyn Fn()> = Rc::new({
            let slot = slot.clone();
            move || with(&slot, PullsPage::update)
        });
        let bar = FilterBar::new(changed);
        let callbacks = Callbacks {
            toggle_group: Rc::new({
                let slot = slot.clone();
                move |title| with(&slot, |ui| ui.toggle_group(title))
            }),
            sort: Rc::new({
                let slot = slot.clone();
                move |sort| with(&slot, |ui| ui.sort_by(sort))
            }),
            open_pull: Rc::new(|pr: &PullRequest| github::open_uri(&pr.url)),
            show_in_graph: Rc::new({
                let slot = slot.clone();
                move |pr| with(&slot, |ui| ui.show_in_graph(pr))
            }),
            can_show: Rc::new({
                let slot = slot.clone();
                move |pr| slot.borrow().upgrade().is_some_and(|parts| parts.model.local_path(&pr.repo).is_some())
            }),
            only_repo: Rc::new({
                let slot = slot.clone();
                move |repo| with(&slot, |ui| ui.bar.only_repo(repo))
            }),
            only_author: Rc::new({
                let slot = slot.clone();
                move |author| with(&slot, |ui| ui.bar.only_author(author))
            }),
            locked: Rc::new({
                let slot = slot.clone();
                move || with(&slot, PullsPage::inspect)
            }),
        };
        inbox.connect_locked({
            let slot = slot.clone();
            move || with(&slot, PullsPage::inspect)
        });
        let inspector = Inspector::new(pull_detail::Callbacks {
            open: Rc::new({
                let slot = slot.clone();
                move || with(&slot, PullsPage::open_selected)
            }),
            can_show: Rc::new({
                let slot = slot.clone();
                move |repo| slot.borrow().upgrade().is_some_and(|parts| parts.model.local_path(repo).is_some())
            }),
            show_in_graph: Rc::new({
                let slot = slot.clone();
                move |repo| with(&slot, |ui| ui.show_repo(repo))
            }),
            open_file: Rc::new({
                let slot = slot.clone();
                move |repo, number, file| with(&slot, |ui| ui.dock.open_file(repo, number, file))
            }),
        });
        let table = PullTable::new(callbacks);
        let none = adw::StatusPage::builder().vexpand(true).icon_name("edit-find-symbolic").build();
        let pages = gtk::Stack::new();
        pages.add_named(table.widget(), Some("list"));
        pages.add_named(&none, Some("none"));
        let note = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .hexpand(true)
            .margin_start(12)
            .margin_end(12)
            .margin_top(6)
            .margin_bottom(6)
            .css_classes(["commit-context", "status-caution"])
            .visible(false)
            .build();
        let sso = gtk::Button::builder()
            .label(tr("Authorize token for SSO…"))
            .css_classes(["flat"])
            .valign(gtk::Align::Center)
            .margin_end(8)
            .visible(false)
            .build();
        let note_row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        note_row.append(&note);
        note_row.append(&sso);
        let content = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        content.append(bar.widget());
        content.append(&note_row);
        content.append(&pages);
        let body = gtk::Stack::builder().hhomogeneous(false).vhomogeneous(false).build();
        body.add_named(&content, Some("pulls"));
        body.add_named(inbox.widget(), Some("inbox"));
        let convo_toggle = gtk::ToggleButton::builder()
            .icon_name(icons::PANEL_BOTTOM)
            .tooltip_text(tr("Show or hide the conversation"))
            .visible(false)
            .build();
        let focus_slot = slot.clone();
        let dock = Dock::new(body.upcast_ref(), &convo_toggle, move || {
            with(&focus_slot, |ui| if ui.inbox_open.get() { ui.inbox.focus() } else { ui.table.focus() })
        });
        dock.connect_file({
            let slot = slot.clone();
            move |path| with(&slot, |ui| ui.inspector.set_open_file(path))
        });
        let details = adw::OverlaySplitView::builder()
            .sidebar(inspector.widget())
            .content(dock.widget())
            .sidebar_position(gtk::PackType::End)
            .min_sidebar_width(300.0)
            .max_sidebar_width(480.0)
            .sidebar_width_fraction(0.32)
            .build();
        // The least width is the visible page's. By default a stack asks for the widest of all its pages, and the sign-in message is wide.
        let stack = gtk::Stack::builder().hhomogeneous(false).vhomogeneous(false).build();
        stack.add_named(&details, Some("content"));
        stack.add_named(&message, Some("message"));

        let status = gtk::Box::builder().spacing(8).halign(gtk::Align::Center).css_classes(["status-line"]).build();
        let (core, tail) = (gtk::Box::builder().spacing(8).build(), gtk::Box::builder().spacing(8).build());
        status.append(&core);
        status.append(&tail);
        let details_toggle = gtk::ToggleButton::builder()
            .icon_name("sidebar-show-right-symbolic")
            .tooltip_text(tr("Show or hide the pull request details"))
            .visible(false)
            .build();
        let refresh = gtk::Button::builder()
            .icon_name("view-refresh-symbolic")
            .tooltip_text(tr("Refresh"))
            .action_name("win.refresh")
            .visible(false)
            .build();
        crate::pane::bind(&details_toggle, &details, "pull-details");

        let ui = PullsPage(Rc::new(Parts {
            window: window.clone(),
            ctx: ctx.clone(),
            sidebar: sidebar.clone(),
            active: Cell::new(false),
            model,
            inbox_model,
            inbox,
            body,
            inspector,
            dock,
            inbox_open: Cell::new(false),
            stack,
            message,
            action,
            offer: Cell::new(Offer::Nothing),
            status,
            core,
            tail,
            details,
            details_toggle,
            convo_toggle,
            bar,
            table,
            pages,
            none,
            note,
            sso,
            refresh,
            scope: Cell::new(PullsScope::NeedsYou),
            order: Cell::new(Order::default()),
            collapsed: RefCell::default(),
        }));
        slot.replace(Rc::downgrade(&ui.0));
        ui.wire(&slot);
        ui.update();
        ui
    }

    /// What the page puts in the window: its content, the status line, and the buttons of the header (hidden until the page shows).
    pub fn widget(&self) -> &gtk::Stack {
        &self.stack
    }

    pub fn status_widget(&self) -> &gtk::Box {
        &self.status
    }

    pub fn header_buttons(&self) -> [&gtk::Widget; 3] {
        [self.refresh.upcast_ref(), self.details_toggle.upcast_ref(), self.convo_toggle.upcast_ref()]
    }

    /// What a narrow window folds: the inspector, which then covers the table, and the end of the status line.
    pub fn narrow_parts(&self) -> (&adw::OverlaySplitView, &gtk::Box) {
        (&self.details, &self.tail)
    }

    /// Shows a list or the inbox. Any other place takes the page off the screen.
    pub fn show(&self, place: Place) {
        match place {
            Place::Pulls(scope) => {
                self.inbox_open.set(false);
                self.scope.set(scope);
            }
            Place::Inbox => self.inbox_open.set(true),
            Place::Graph | Place::Changes | Place::Compare | Place::Search => return self.set_active(false),
        }
        self.set_active(true);
        self.update();
        self.inspect();
    }

    fn set_active(&self, active: bool) {
        self.active.set(active);
        for button in self.header_buttons() {
            button.set_visible(active);
        }
        if let Some(action) =
            self.window.lookup_action("refresh").and_then(|action| action.downcast::<gio::SimpleAction>().ok())
        {
            action.set_enabled(active);
        }
    }

    /// Locks the pull request with this address in the list that is shown. When a filter or a closed group hides it, they are cleared.
    pub fn reveal(&self, url: &str) -> bool {
        if self.table.lock_url(url) {
            return true;
        }
        self.bar.reset();
        self.collapsed.borrow_mut().clear();
        self.update();
        self.table.lock_url(url)
    }

    /// Puts the keyboard on the list the page shows.
    pub fn focus_main(&self) {
        if self.inbox_open.get() {
            self.inbox.focus();
        } else {
            self.table.focus();
        }
    }

    /// The inspector of the pull request or the thread, and the keyboard on its rows.
    pub fn details_panel(&self) -> Panel {
        let (split, toggle, inspector) = (self.details.clone(), self.details_toggle.clone(), self.inspector.clone());
        let shown = split.clone();
        Panel::new(
            self.inspector.widget(),
            move || shown.shows_sidebar(),
            move |on| {
                if split.shows_sidebar() != on {
                    toggle.emit_clicked();
                }
            },
            move || inspector.focus(),
        )
    }

    /// The conversation or the patch of a file, which the header button shows once a pull request is chosen.
    pub fn bottom_panel(&self) -> Panel {
        let (toggle, shown) = (self.convo_toggle.clone(), self.convo_toggle.clone());
        Panel::with_body(
            self.dock.panel(),
            move || shown.is_sensitive() && shown.is_active(),
            move |on| {
                if toggle.is_sensitive() && toggle.is_active() != on {
                    toggle.set_active(on);
                }
            },
        )
    }

    /// The keyboard goes to the list of the inbox, which is what its shortcut is for.
    pub fn focus_inbox(&self) {
        if self.inbox_open.get() {
            self.inbox.focus();
        }
    }

    fn wire(&self, slot: &Slot) {
        let refresh = gio::ActionEntry::builder("refresh")
            .activate({
                let slot = slot.clone();
                move |_: &adw::ApplicationWindow, _, _| {
                    with(&slot, |ui| {
                        ui.model.refresh();
                        ui.inbox_model.refresh();
                    })
                }
            })
            .build();
        // On the pages of a repository the same key looks for a commit: it goes to the Search page.
        let filter = gio::ActionEntry::builder("filter")
            .activate({
                let slot = slot.clone();
                move |window: &adw::ApplicationWindow, _, _| {
                    with(&slot, |ui| {
                        if !ui.active.get() {
                            gio::prelude::ActionGroupExt::activate_action(window, "go-search", None);
                        } else if ui.inbox_open.get() {
                            ui.inbox.focus_search()
                        } else {
                            ui.bar.focus_search()
                        }
                    })
                }
            })
            .build();
        self.window.add_action_entries([refresh, filter]);
        // The refresh button and its shortcut are for the page, and off while it is not shown.
        self.set_active(false);
        self.sso.connect_clicked(|_| {
            if let Some(url) = github::session().sso_url() {
                github::open_uri(&url);
            }
        });
        self.action.connect_clicked({
            let slot = slot.clone();
            move |_| {
                with(&slot, |ui| match ui.offer.get() {
                    Offer::SignIn => github::present_account(&ui.window),
                    Offer::TryAgain => ui.model.refresh(),
                    Offer::Sso => {
                        if let Some(url) = github::session().sso_url() {
                            github::open_uri(&url);
                        }
                    }
                    Offer::Nothing => {}
                })
            }
        });
        // The listeners hold the window weakly and are taken off when it goes.
        let ids = (
            self.model.connect({
                let slot = slot.clone();
                move || with(&slot, PullsPage::update)
            }),
            github::session().connect({
                let slot = slot.clone();
                move |_| with(&slot, PullsPage::update)
            }),
            self.inbox_model.connect({
                let slot = slot.clone();
                move || with(&slot, PullsPage::update)
            }),
        );
        let ticker = glib::timeout_add_seconds_local(30, {
            let slot = slot.clone();
            move || {
                if slot.borrow().upgrade().is_none() {
                    return glib::ControlFlow::Break;
                }
                with(&slot, PullsPage::status_line);
                glib::ControlFlow::Continue
            }
        });
        let ticker = RefCell::new(Some(ticker));
        // Something has to hold the window strongly, or its handlers go with the last reference to it that is not theirs.
        let keep = Rc::new(RefCell::new(Some(self.clone())));
        let (model, inbox_model) = (self.model.clone(), self.inbox_model.clone());
        self.window.connect_destroy(move |_| {
            model.disconnect(ids.0);
            github::session().disconnect(ids.1);
            inbox_model.disconnect(ids.2);
            if let Some(ticker) = ticker.take() {
                ticker.remove();
            }
            drop(keep.borrow_mut().take());
        });
    }

    fn toggle_group(&self, title: &str) {
        {
            let mut folded = self.collapsed.borrow_mut();
            if !folded.remove(title) {
                folded.insert(title.to_string());
            }
        }
        self.update();
    }

    fn sort_by(&self, sort: Sort) {
        self.order.set(self.order.get().after_click(sort));
        self.update();
    }

    fn show_in_graph(&self, pr: &PullRequest) {
        self.show_repo(&pr.repo);
    }

    fn show_repo(&self, repo: &str) {
        if let Some(path) = self.model.local_path(repo) {
            open(&self.ctx, &path, None);
        }
    }

    /// The locked line of the page that shows, in the inspector. Nothing locked tells what to do.
    fn inspect(&self) {
        if self.inbox_open.get() {
            match self.inbox.locked() {
                Some(item) => {
                    let subject = inbox::inspect::subject(&item, &glib::TimeZone::local());
                    self.dock
                        .select(subject.number.filter(|_| subject.pull).map(|number| (subject.repo.as_str(), number)));
                    self.inspector.show(subject);
                }
                None => {
                    self.dock.select(None);
                    self.inspector.clear(&tr(THREAD_HINT));
                }
            }
            return;
        }
        match self.table.locked() {
            Some(pr) => {
                let (repo, number, url) = (pr.repo.clone(), pr.number, pr.url.clone());
                self.dock.select(Some((&repo, number)));
                self.inspector.show(Subject {
                    repo,
                    number: Some(number),
                    pull: true,
                    title: None,
                    fallback: Some(pr),
                    reason: None,
                    facts: Vec::new(),
                    url: Some(url),
                });
            }
            None => {
                self.dock.select(None);
                self.inspector.clear(&tr(PULL_HINT));
            }
        }
    }

    /// Opens what the inspector shows. A thread of the inbox is marked read as it is opened.
    fn open_selected(&self) {
        if self.inbox_open.get() {
            if let Some(item) = self.inbox.locked() {
                self.inbox_model.open(&item.id);
            }
        } else if let Some(pr) = self.table.locked() {
            github::open_uri(&pr.url);
        }
    }

    fn say(&self, title: &str, description: &str, button: Option<(&str, Offer)>) {
        self.message.set_title(title);
        self.message.set_description(Some(description));
        self.offer.set(button.map_or(Offer::Nothing, |(_, offer)| offer));
        self.action.set_visible(button.is_some());
        if let Some((label, _)) = button {
            self.action.set_label(label);
        }
        self.stack.set_visible_child_name("message");
    }

    fn update(&self) {
        let state = github::session().state();
        let signed_in = matches!(state, State::SignedIn(_));
        let sections = self.model.sections();
        self.refresh.set_sensitive(signed_in && !self.model.loading() && !self.inbox_model.loading());
        // The counts are the sidebar's, so they follow the lists whether or not the page is shown.
        self.sidebar.set_unread(if signed_in { self.inbox_model.summary().unread } else { 0 });
        for scope in PullsScope::ALL {
            self.sidebar.set_pulls(
                scope,
                sections.as_deref().filter(|_| signed_in).map_or(0, |sections| count(sections, scope)),
            );
        }
        if !self.active.get() {
            return;
        }
        match (&state, sections) {
            // The inbox is shown whether or not the pull requests have been read.
            (State::SignedIn(_), _) if self.inbox_open.get() => {
                self.stack.set_visible_child_name("content");
                self.body.set_visible_child_name("inbox");
                self.inbox.update();
            }
            (State::SignedIn(_), Some(sections)) => {
                self.stack.set_visible_child_name("content");
                self.body.set_visible_child_name("pulls");
                self.draw(&sections);
            }
            (State::SignedIn(_), None) => match self.model.error() {
                Some(error) if github::session().needs_sso() => self.say(
                    &tr("Could not read the pull requests"),
                    &error,
                    Some((&tr("Authorize token for SSO…"), Offer::Sso)),
                ),
                Some(error) => {
                    self.say(&tr("Could not read the pull requests"), &error, Some((&tr("Try again"), Offer::TryAgain)))
                }
                None => self.say(&tr("Reading the pull requests"), "", None),
            },
            (State::Checking, _) => self.say(&tr("Checking the account"), "", None),
            (State::SignedOut(reason), _) => {
                let fallback = tr("Add a token to see the pull requests that are yours or waiting for your review.");
                let text = reason.as_deref().unwrap_or(&fallback);
                self.say(
                    &tr_f!("Sign in to {service}", service = atlas_github::hosts::service()),
                    text,
                    Some((&tr("Sign in…"), Offer::SignIn)),
                );
            }
        }
        self.status_line();
    }

    fn draw(&self, sections: &Rc<SectionMap>) {
        let all = all_pulls(sections);
        self.bar.offer(&all);
        let (view, text) = (self.bar.view(), self.bar.text());
        let shown = groups(sections, self.scope.get(), &view, &text);
        let mut names: Vec<String> = Vec::new();
        for pr in &all {
            if !names.contains(&pr.repo) {
                names.push(pr.repo.clone());
            }
        }
        let entries = flatten(&shown, &self.collapsed.borrow(), &repo_labels(&names), self.order.get());
        self.table.set(entries, self.order.get());
        if shown.is_empty() {
            let (title, description) = none_text(self.scope.get(), view.is_filtering() || !text.trim().is_empty());
            let (title, description) = (tr(title), tr(description));
            self.none.set_title(&title);
            self.none.set_description(Some(&description));
            self.pages.set_visible_child_name("none");
        } else {
            self.pages.set_visible_child_name("list");
        }
        // GitHub can say at sign-in that the token needs authorising, before any read was refused: the button never stands alone.
        let needs_sso = github::session().needs_sso();
        let note = self.model.note().or_else(|| needs_sso.then(|| tr(SAML_NOTE)));
        self.note.set_visible(note.is_some());
        self.note.set_label(note.as_deref().unwrap_or(""));
        self.sso.set_visible(needs_sso);
    }

    // The counts from what the model holds, then when it was read and from where.
    fn status_line(&self) {
        if !self.active.get() {
            return;
        }
        clear(&self.core);
        clear(&self.tail);
        let State::SignedIn(account) = github::session().state() else {
            self.core.append(&gtk::Label::builder().label(tr("Pull requests")).css_classes(["status-name"]).build());
            return;
        };
        let sections = self.model.sections();
        let items = if self.inbox_open.get() {
            inbox::plan(
                &self.inbox_model.summary(),
                self.inbox_model.refreshed(),
                now_secs(),
                &account.host,
                self.inbox_model.error().as_deref(),
            )
        } else {
            let attention = self.inbox_model.attention(sections.as_deref());
            let summary = summarize_pulls(sections.as_deref(), &attention);
            plan(&summary, self.model.refreshed(), now_secs(), &account.host, self.model.error().as_deref())
        };
        let dot = || gtk::Box::builder().css_classes(["status-dot"]).valign(gtk::Align::Center).build();
        for item in &items {
            let into = if item.narrow { &self.tail } else { &self.core };
            if item.narrow || into.first_child().is_some() {
                into.append(&dot());
            }
            // A label that can be cut short lets a narrow window shrink; without it the header sets the window's least width.
            let label = gtk::Label::builder().label(&item.text).ellipsize(gtk::pango::EllipsizeMode::End).build();
            if item.tone == Tone::Caution {
                label.add_css_class("status-caution");
            }
            into.append(&label);
        }
        if self.model.loading() || self.inbox_model.loading() {
            self.core.append(&gtk::Spinner::builder().spinning(true).build());
        }
    }
}

impl std::ops::Deref for PullsPage {
    type Target = Parts;

    fn deref(&self) -> &Parts {
        &self.0
    }
}
