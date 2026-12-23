//! The pull request window: the four scopes on the left, the filter bar and the table, and a status line in the header that starts with the
//! counts. One window for the process; the pull requests themselves are read by the model.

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
use super::model::Model;
use super::rows::{Order, Sort, flatten};
use super::status::{Tone, plan};
use super::table::{Callbacks, PullTable};
use crate::conversation::Dock;
use crate::github::{self, State};
use crate::icons;
use crate::inbox::{self, InboxPage};
use crate::open::{Ctx, open};
use crate::poll::now_secs;
use crate::pull_detail::{self, Inspector, Subject};

// Narrower than this the scopes cover the table instead of sitting beside it. The least width with the scopes beside the table is
// about 764 px; the condition is above that, or a window held at its least width would never be narrow enough for it.
const COLLAPSE_BELOW: &str = "max-width: 800px";
// Narrower than this the status line drops the age of the list and the host.
const SHORTEN_BELOW: &str = "max-width: 900px";
// Narrower than this the details cover the table instead of sitting beside it.
const DETAILS_BELOW: &str = "max-width: 1000px";

const PULL_HINT: &str = "Select a pull request to see its details here.";
const THREAD_HINT: &str = "Select a notification to read it here.";

thread_local! {
    static OPEN: RefCell<Option<glib::WeakRef<adw::ApplicationWindow>>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Offer {
    Nothing,
    SignIn,
    TryAgain,
}

struct Parts {
    window: adw::ApplicationWindow,
    ctx: Ctx,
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
    inbox_count: gtk::Label,
    stack: gtk::Stack,
    message: adw::StatusPage,
    action: gtk::Button,
    offer: Cell<Offer>,
    // The counts, then what a narrow window drops: when the list was read and from where.
    core: gtk::Box,
    tail: gtk::Box,
    scopes: gtk::ListBox,
    counts: Vec<(PullsScope, gtk::Label)>,
    bar: FilterBar,
    table: PullTable,
    pages: gtk::Stack,
    none: adw::StatusPage,
    note: gtk::Label,
    refresh: gtk::Button,
    scope: Cell<PullsScope>,
    order: Cell<Order>,
    collapsed: RefCell<HashSet<String>>,
}

#[derive(Clone)]
struct Ui(Rc<Parts>);

type Slot = Rc<RefCell<Weak<Parts>>>;

fn with(slot: &Slot, run: impl FnOnce(&Ui)) {
    if let Some(parts) = slot.borrow().upgrade() {
        run(&Ui(parts));
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn sidebar_row(list: &gtk::ListBox, title: &str) -> gtk::Label {
    let title = gtk::Label::builder().label(title).xalign(0.0).hexpand(true).build();
    let number = gtk::Label::builder().label("0").css_classes(["dim-label"]).build();
    let line = gtk::Box::builder().spacing(8).margin_top(4).margin_bottom(4).margin_start(4).margin_end(4).build();
    line.append(&title);
    line.append(&number);
    list.append(&gtk::ListBoxRow::builder().child(&line).build());
    number
}

/// The four pull request lists, then the inbox under a line of its own. The inbox is the row after the lists.
fn sidebar(counts: &mut Vec<(PullsScope, gtk::Label)>) -> (gtk::ListBox, gtk::Label) {
    let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::Single).css_classes(["navigation-sidebar"]).build();
    for scope in PullsScope::ALL {
        counts.push((scope, sidebar_row(&list, scope.title())));
    }
    let inbox = sidebar_row(&list, "Inbox");
    list.set_header_func(|row, _| {
        row.set_header(if row.index() == PullsScope::ALL.len() as i32 { Some(gtk::Separator::new(gtk::Orientation::Horizontal)) } else { None::<gtk::Separator> }.as_ref());
    });
    (list, inbox)
}

fn none_text(scope: PullsScope, filtering: bool) -> (&'static str, &'static str) {
    if filtering {
        return ("Nothing matches", "Clear the filters to see more.");
    }
    match scope {
        PullsScope::NeedsYou => ("Nothing needs you", "No review is asked of you and none of your pull requests needs attention."),
        PullsScope::Mine => ("No pull requests of yours", "The open ones you wrote show here."),
        PullsScope::Drafts => ("No drafts", "Your pull requests that are drafts show here."),
        PullsScope::AllOpen => ("No open pull requests", ""),
    }
}

impl Ui {
    fn build(ctx: &Ctx) -> Self {
        let slot: Slot = Rc::default();
        let model = super::model::shared();
        let (message, action) = (adw::StatusPage::builder().vexpand(true).build(), gtk::Button::builder().halign(gtk::Align::Center).css_classes(["pill", "suggested-action"]).build());
        message.set_child(Some(&action));
        let mut counts = Vec::new();
        let (scopes, inbox_count) = sidebar(&mut counts);
        let inbox = InboxPage::new();
        let inbox_model = inbox::shared();
        let changed: Rc<dyn Fn()> = Rc::new({
            let slot = slot.clone();
            move || with(&slot, Ui::update)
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
            selected: Rc::new({
                let slot = slot.clone();
                move || with(&slot, Ui::inspect)
            }),
        };
        inbox.connect_selected({
            let slot = slot.clone();
            move || with(&slot, Ui::inspect)
        });
        let inspector = Inspector::new(pull_detail::Callbacks {
            open: Rc::new({
                let slot = slot.clone();
                move || with(&slot, Ui::open_selected)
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
        let note = gtk::Label::builder().xalign(0.0).wrap(true).margin_start(12).margin_end(12).margin_top(6).margin_bottom(6).css_classes(["commit-context", "status-caution"]).visible(false).build();
        let content = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        content.append(bar.widget());
        content.append(&note);
        content.append(&pages);
        let body = gtk::Stack::builder().hhomogeneous(false).vhomogeneous(false).build();
        body.add_named(&content, Some("pulls"));
        body.add_named(inbox.widget(), Some("inbox"));
        let convo_toggle = gtk::ToggleButton::builder().icon_name(icons::PANEL_BOTTOM).tooltip_text("Show or hide the conversation").build();
        let focus_slot = slot.clone();
        let dock = Dock::new(body.upcast_ref(), &convo_toggle, move || with(&focus_slot, |ui| if ui.inbox_open.get() { ui.inbox.focus() } else { ui.table.focus() }));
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
        let split = adw::OverlaySplitView::builder().sidebar(&scopes).content(&details).min_sidebar_width(180.0).max_sidebar_width(240.0).build();
        // The least width is the visible page's. By default a stack asks for the widest of all its pages, and the sign-in message is wide.
        let stack = gtk::Stack::builder().hhomogeneous(false).build();
        stack.add_named(&split, Some("content"));
        stack.add_named(&message, Some("message"));

        let status = gtk::Box::builder().spacing(8).halign(gtk::Align::Center).css_classes(["status-line"]).build();
        let (core, tail) = (gtk::Box::builder().spacing(8).build(), gtk::Box::builder().spacing(8).build());
        status.append(&core);
        status.append(&tail);
        let toggle = gtk::ToggleButton::builder().icon_name("sidebar-show-symbolic").tooltip_text("Pull request lists").active(true).visible(false).build();
        let details_toggle = gtk::ToggleButton::builder().icon_name("sidebar-show-right-symbolic").tooltip_text("Show or hide the pull request details").build();
        let refresh = gtk::Button::builder().icon_name("view-refresh-symbolic").tooltip_text("Refresh").action_name("win.refresh").build();
        let menu = gio::Menu::new();
        menu.append(Some("GitHub account…"), Some("app.github-account"));
        menu.append(Some("Settings"), Some("app.settings"));
        let header = adw::HeaderBar::builder().title_widget(&status).build();
        header.pack_start(&toggle);
        header.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).primary(true).tooltip_text("Main menu").build());
        header.pack_end(&refresh);
        header.pack_end(&details_toggle);
        header.pack_end(&convo_toggle);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&stack));
        let window = adw::ApplicationWindow::builder().application(&ctx.app).title("Pull requests").default_width(1280).default_height(680).content(&view).build();
        toggle.bind_property("active", &split, "show-sidebar").bidirectional().sync_create().build();
        crate::pane::bind(&details_toggle, &details, "pull-details");
        split.bind_property("collapsed", &toggle, "visible").sync_create().build();
        // Only the last breakpoint whose condition holds applies, and they do not add up: the narrower one repeats what the wider one does.
        let cover = |breakpoint: &adw::Breakpoint| {
            breakpoint.add_setter(&details, "collapsed", Some(&true.to_value()));
            breakpoint.add_setter(&details, "show-sidebar", Some(&false.to_value()));
        };
        if let Ok(condition) = adw::BreakpointCondition::parse(DETAILS_BELOW) {
            let middle = adw::Breakpoint::new(condition);
            cover(&middle);
            window.add_breakpoint(middle);
        }
        if let Ok(condition) = adw::BreakpointCondition::parse(SHORTEN_BELOW) {
            let short = adw::Breakpoint::new(condition);
            short.add_setter(&tail, "visible", Some(&false.to_value()));
            cover(&short);
            window.add_breakpoint(short);
        }
        if let Ok(condition) = adw::BreakpointCondition::parse(COLLAPSE_BELOW) {
            let narrow = adw::Breakpoint::new(condition);
            narrow.add_setter(&tail, "visible", Some(&false.to_value()));
            narrow.add_setter(&split, "collapsed", Some(&true.to_value()));
            narrow.add_setter(&split, "show-sidebar", Some(&false.to_value()));
            cover(&narrow);
            window.add_breakpoint(narrow);
        }

        let ui = Ui(Rc::new(Parts {
            window,
            ctx: ctx.clone(),
            model,
            inbox_model,
            inbox,
            body,
            inspector,
            dock,
            inbox_open: Cell::new(false),
            inbox_count,
            stack,
            message,
            action,
            offer: Cell::new(Offer::Nothing),
            core,
            tail,
            scopes,
            counts,
            bar,
            table,
            pages,
            none,
            note,
            refresh,
            scope: Cell::new(PullsScope::NeedsYou),
            order: Cell::new(Order::default()),
            collapsed: RefCell::default(),
        }));
        slot.replace(Rc::downgrade(&ui.0));
        ui.wire(&slot);
        ui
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
        let go = |name: &str, index: i32| {
            let slot = slot.clone();
            gio::ActionEntry::builder(name)
                .activate(move |_: &adw::ApplicationWindow, _, _| {
                    with(&slot, |ui| {
                        if let Some(row) = ui.scopes.row_at_index(index) {
                            ui.scopes.select_row(Some(&row));
                        }
                        // The shortcut is for working in the inbox, so the keyboard goes to its list.
                        if ui.inbox_open.get() {
                            ui.inbox.focus();
                        }
                    })
                })
                .build()
        };
        let filter = gio::ActionEntry::builder("filter")
            .activate({
                let slot = slot.clone();
                move |_: &adw::ApplicationWindow, _, _| {
                    with(&slot, |ui| if ui.inbox_open.get() { ui.inbox.focus_search() } else { ui.bar.focus_search() })
                }
            })
            .build();
        self.window.add_action_entries([refresh, filter, go("go-needs-you", 0), go("go-inbox", PullsScope::ALL.len() as i32)]);
        self.action.connect_clicked({
            let slot = slot.clone();
            move |_| {
                with(&slot, |ui| match ui.offer.get() {
                    Offer::SignIn => github::present_account(&ui.window),
                    Offer::TryAgain => ui.model.refresh(),
                    Offer::Nothing => {}
                })
            }
        });
        self.scopes.connect_row_selected({
            let slot = slot.clone();
            move |_, row| {
                let Some(row) = row else { return };
                let index = row.index() as usize;
                with(&slot, |ui| {
                    ui.inbox_open.set(index >= PullsScope::ALL.len());
                    if let Some(scope) = PullsScope::ALL.get(index).copied() {
                        ui.scope.set(scope);
                    }
                    ui.update();
                    ui.inspect();
                });
            }
        });
        // The listeners hold the window weakly and are taken off when it goes.
        let ids = (
            self.model.connect({
                let slot = slot.clone();
                move || with(&slot, Ui::update)
            }),
            github::session().connect({
                let slot = slot.clone();
                move |_| with(&slot, Ui::update)
            }),
            self.inbox_model.connect({
                let slot = slot.clone();
                move || with(&slot, Ui::update)
            }),
        );
        let ticker = glib::timeout_add_seconds_local(30, {
            let slot = slot.clone();
            move || {
                if slot.borrow().upgrade().is_none() {
                    return glib::ControlFlow::Break;
                }
                with(&slot, Ui::status_line);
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
        if let Some(row) = self.scopes.row_at_index(0) {
            self.scopes.select_row(Some(&row));
        }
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

    /// The selected line of the page that shows, in the inspector. Nothing selected tells what to do.
    fn inspect(&self) {
        if self.inbox_open.get() {
            match self.inbox.selected() {
                Some(item) => {
                    let subject = inbox::inspect::subject(&item, &glib::TimeZone::local());
                    self.dock.select(subject.number.filter(|_| subject.pull).map(|number| (subject.repo.as_str(), number)));
                    self.inspector.show(subject);
                }
                None => {
                    self.dock.select(None);
                    self.inspector.clear(THREAD_HINT);
                }
            }
            return;
        }
        match self.table.selected() {
            Some(pr) => {
                let (repo, number, url) = (pr.repo.clone(), pr.number, pr.url.clone());
                self.dock.select(Some((&repo, number)));
                self.inspector.show(Subject { repo, number: Some(number), pull: true, title: None, fallback: Some(pr), reason: None, facts: Vec::new(), url: Some(url) });
            }
            None => {
                self.dock.select(None);
                self.inspector.clear(PULL_HINT);
            }
        }
    }

    /// Opens what the inspector shows. A thread of the inbox is marked read as it is opened.
    fn open_selected(&self) {
        if self.inbox_open.get() {
            if let Some(item) = self.inbox.selected() {
                self.inbox_model.open(&item.id);
            }
        } else if let Some(pr) = self.table.selected() {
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
        self.refresh.set_sensitive(matches!(state, State::SignedIn(_)) && !self.model.loading() && !self.inbox_model.loading());
        self.inbox_count.set_label(&self.inbox_model.summary().unread.to_string());
        match (&state, self.model.sections()) {
            // The inbox is shown whether or not the pull requests have been read.
            (State::SignedIn(_), sections) if self.inbox_open.get() => {
                self.stack.set_visible_child_name("content");
                if let Some(sections) = &sections {
                    for (scope, label) in &self.counts {
                        label.set_label(&count(sections, *scope).to_string());
                    }
                }
                self.body.set_visible_child_name("inbox");
                self.inbox.update();
            }
            (State::SignedIn(_), Some(sections)) => {
                self.stack.set_visible_child_name("content");
                self.body.set_visible_child_name("pulls");
                self.draw(&sections);
            }
            (State::SignedIn(_), None) => match self.model.error() {
                Some(error) => self.say("Could not read the pull requests", &error, Some(("Try again", Offer::TryAgain))),
                None => self.say("Reading the pull requests", "", None),
            },
            (State::Checking, _) => self.say("Checking the account", "", None),
            (State::SignedOut(reason), _) => {
                let text = reason.as_deref().unwrap_or("Add a token to see the pull requests that are yours or waiting for your review.");
                self.say("Sign in to GitHub", text, Some(("Sign in…", Offer::SignIn)));
            }
        }
        self.status_line();
    }

    fn draw(&self, sections: &Rc<SectionMap>) {
        for (scope, label) in &self.counts {
            label.set_label(&count(sections, *scope).to_string());
        }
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
            self.none.set_title(title);
            self.none.set_description(Some(description));
            self.pages.set_visible_child_name("none");
        } else {
            self.pages.set_visible_child_name("list");
        }
        let note = self.model.note();
        self.note.set_visible(note.is_some());
        self.note.set_label(note.as_deref().unwrap_or(""));
    }

    // The counts from what the model holds, then when it was read and from where.
    fn status_line(&self) {
        clear(&self.core);
        clear(&self.tail);
        let State::SignedIn(account) = github::session().state() else {
            self.core.append(&gtk::Label::builder().label("Pull requests").css_classes(["status-name"]).build());
            return;
        };
        let sections = self.model.sections();
        let items = if self.inbox_open.get() {
            inbox::plan(&self.inbox_model.summary(), self.inbox_model.refreshed(), now_secs(), &account.host, self.inbox_model.error().as_deref())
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

impl std::ops::Deref for Ui {
    type Target = Parts;

    fn deref(&self) -> &Parts {
        &self.0
    }
}

/// Shows the window, or brings the one that is open forward.
pub fn present(ctx: &Ctx) {
    if let Some(window) = OPEN.with(|open| open.borrow().as_ref().and_then(glib::WeakRef::upgrade)) {
        window.present();
        return;
    }
    let ui = Ui::build(ctx);
    OPEN.with(|open| *open.borrow_mut() = Some(ui.window.downgrade()));
    ui.update();
    ui.window.present();
}
