//! The inbox page: the tabs and the filters on top, the table, and under it the buttons for the selected thread. It draws what the model
//! holds and asks the model to open, finish or mute a thread.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_github::notification::Notification;
use atlas_github::notification_view::NotificationView;
use atlas_github::repo_names::repo_labels;
use gtk::glib;

use super::model::{self, Model};
use super::rows::{Order, Sort, days, flatten, reason_label};
use super::table::{Callbacks, InboxTable};
use crate::i18n::{n_, tr, tr_f};
use crate::pulls::filter_bar::{MenuFilter, Options, flip};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Unread,
    All,
    Participating,
}

pub struct Parts {
    root: gtk::Box,
    model: Model,
    table: InboxTable,
    tabs: [(Tab, gtk::ToggleButton); 3],
    reasons: MenuFilter,
    repos: MenuFilter,
    clear: gtk::Button,
    // Shows the threads the settings leave out, when there are any.
    hidden: gtk::ToggleButton,
    show_hidden: Cell<bool>,
    mark_all: gtk::Button,
    search: gtk::SearchEntry,
    pages: gtk::Stack,
    none: adw::StatusPage,
    note: gtk::Label,
    open: gtk::Button,
    done: gtk::Button,
    mute: gtk::Button,
    // Told when the selected thread changes, for the inspector.
    picked: RefCell<Option<Rc<dyn Fn()>>>,
    tab: Cell<Tab>,
    view: RefCell<NotificationView>,
    text: RefCell<String>,
    order: Cell<Order>,
    collapsed: RefCell<HashSet<String>>,
    // What the menus list now, so that an open menu is not rebuilt for nothing.
    reason_options: RefCell<Options>,
    repo_options: RefCell<Options>,
}

#[derive(Clone)]
pub struct InboxPage(Rc<Parts>);

type Slot = Rc<RefCell<Weak<Parts>>>;

fn with(slot: &Slot, run: impl FnOnce(&InboxPage)) {
    if let Some(parts) = slot.borrow().upgrade() {
        run(&InboxPage(parts));
    }
}

/// The inbox on the web, for the messages the API does not list.
fn web_inbox_button() -> gtk::Button {
    let service = atlas_github::hosts::service();
    let button = gtk::Button::builder()
        .label(tr_f!("{service} inbox", service = service))
        .tooltip_text(tr_f!(
            "{service} does not give apps every message. Some, such as security advisories, may be only in the inbox on the web.",
            service = service
        ))
        .css_classes(["flat"])
        .build();
    button.connect_clicked(|_| {
        let host =
            crate::github::session().link().map_or_else(|| "github.com".to_string(), |link| link.host().to_string());
        crate::github::open_uri(&format!("https://{host}/notifications"));
    });
    button
}

fn thread_buttons() -> (gtk::Button, gtk::Button, gtk::Button) {
    let button =
        |label: &str, tip: &str| gtk::Button::builder().label(label).tooltip_text(tip).sensitive(false).build();
    (
        button(&tr("Open"), &tr_f!("{open}. Return does the same.", open = crate::github::open_on())),
        button(&tr("Done"), &tr("Take it out of the inbox. D does the same.")),
        button(&tr("Mute"), &tr("Stop being told about it, and take it out. M does the same.")),
    )
}

impl InboxPage {
    pub fn new() -> Self {
        let slot: Slot = Rc::default();
        let model = model::shared();
        // The underlined letters are the keys: Alt+U, Alt+A and Alt+P, so that the tabs can be reached from the list.
        let tabs = [(Tab::Unread, n_("_Unread")), (Tab::All, n_("_All")), (Tab::Participating, n_("_Participating"))]
            .map(|(tab, title)| (tab, gtk::ToggleButton::builder().label(tr(title)).use_underline(true).build()));
        tabs[1].1.set_group(Some(&tabs[0].1));
        tabs[2].1.set_group(Some(&tabs[0].1));
        tabs[0].1.set_active(true);
        let tab_box = gtk::Box::builder().css_classes(["linked"]).build();
        for (_, button) in &tabs {
            tab_box.append(button);
        }
        let (reasons, repos) = (MenuFilter::new(n_("Reason")), MenuFilter::new(n_("Repository")));
        let clear = gtk::Button::builder().label(tr("Clear")).css_classes(["flat"]).visible(false).build();
        let hidden = gtk::ToggleButton::builder()
            .css_classes(["flat"])
            .visible(false)
            .tooltip_text(tr("Threads that Settings, Inbox leaves out of the list and of the count."))
            .build();
        let mark_all = gtk::Button::builder()
            .label(tr("Mark all done"))
            .tooltip_text(tr("Take everything this tab shows out of the inbox"))
            .build();
        let search = gtk::SearchEntry::builder()
            .placeholder_text(tr("Filter by title or repository"))
            .hexpand(true)
            .halign(gtk::Align::End)
            .width_chars(24)
            .max_width_chars(28)
            .build();
        let bar = gtk::Box::builder()
            .spacing(4)
            .margin_start(8)
            .margin_end(8)
            .css_classes(["changes-bar", "filter-row"])
            .build();
        for widget in [
            tab_box.upcast::<gtk::Widget>(),
            reasons.button.clone().upcast(),
            repos.button.clone().upcast(),
            clear.clone().upcast(),
            search.clone().upcast(),
            mark_all.clone().upcast(),
        ] {
            bar.append(&widget);
        }
        // A narrow window scrolls the bar sideways instead of making the window wider than the screen.
        let scroller = gtk::ScrolledWindow::builder()
            .child(&bar)
            .hscrollbar_policy(gtk::PolicyType::Automatic)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .min_content_width(0)
            .build();

        let callbacks = Callbacks {
            toggle_group: Rc::new({
                let slot = slot.clone();
                move |title| with(&slot, |page| page.toggle_group(title))
            }),
            sort: Rc::new({
                let slot = slot.clone();
                move |sort| with(&slot, |page| page.sort_by(sort))
            }),
            open: Rc::new({
                let slot = slot.clone();
                move |item| with(&slot, |page| page.model.open(&item.id))
            }),
            done: Rc::new({
                let slot = slot.clone();
                move |item| with(&slot, |page| page.model.done(std::slice::from_ref(&item.id), false))
            }),
            mute: Rc::new({
                let slot = slot.clone();
                move |item| with(&slot, |page| page.model.done(std::slice::from_ref(&item.id), true))
            }),
            only_repo: Rc::new({
                let slot = slot.clone();
                move |repo| with(&slot, |page| page.only_repo(repo))
            }),
            locked: Rc::new({
                let slot = slot.clone();
                move || with(&slot, InboxPage::buttons)
            }),
        };
        let table = InboxTable::new(callbacks);
        let none =
            adw::StatusPage::builder().vexpand(true).icon_name("preferences-system-notifications-symbolic").build();
        let pages = gtk::Stack::new();
        pages.add_named(table.widget(), Some("list"));
        pages.add_named(&none, Some("none"));
        let note = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .margin_start(12)
            .margin_end(12)
            .margin_top(6)
            .margin_bottom(6)
            .css_classes(["commit-context", "status-caution"])
            .visible(false)
            .build();

        let (open, done, mute) = thread_buttons();
        let hint = gtk::Label::builder()
            .label(tr(
                "Done threads come back only when something new happens in them. A muted thread does not notify again.",
            ))
            .xalign(0.0)
            .hexpand(true)
            .wrap(true)
            .css_classes(["dim-label", "caption"])
            .build();
        let footer =
            gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).margin_top(6).margin_bottom(6).build();
        footer.append(&hint);
        footer.append(&web_inbox_button());
        footer.append(&hidden);
        for button in [&open, &done, &mute] {
            footer.append(button);
        }
        let root = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        for widget in [
            scroller.upcast::<gtk::Widget>(),
            note.clone().upcast(),
            pages.clone().upcast(),
            gtk::Separator::new(gtk::Orientation::Horizontal).upcast(),
            footer.upcast(),
        ] {
            root.append(&widget);
        }

        let page = Self(Rc::new(Parts {
            root,
            model,
            table,
            tabs,
            reasons,
            repos,
            clear,
            hidden,
            show_hidden: Cell::new(false),
            mark_all,
            search,
            pages,
            none,
            note,
            open,
            done,
            mute,
            picked: RefCell::default(),
            tab: Cell::new(Tab::Unread),
            view: RefCell::default(),
            text: RefCell::default(),
            order: Cell::new(Order::default()),
            collapsed: RefCell::default(),
            reason_options: RefCell::default(),
            repo_options: RefCell::default(),
        }));
        slot.replace(Rc::downgrade(&page.0));
        page.wire(&slot);
        page
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn focus(&self) {
        self.table.focus();
    }

    pub fn focus_search(&self) {
        self.search.grab_focus();
    }

    fn wire(&self, slot: &Slot) {
        for (tab, button) in &self.tabs {
            let (slot, tab) = (slot.clone(), *tab);
            button.connect_toggled(move |button| {
                if button.is_active() {
                    with(&slot, |page| {
                        page.tab.set(tab);
                        page.update();
                    });
                }
            });
        }
        self.search.connect_search_changed({
            let slot = slot.clone();
            move |entry| {
                with(&slot, |page| {
                    if *page.text.borrow() != entry.text().as_str() {
                        page.text.replace(entry.text().to_string());
                        page.update();
                    }
                })
            }
        });
        self.clear.connect_clicked({
            let slot = slot.clone();
            move |_| with(&slot, InboxPage::reset)
        });
        self.hidden.connect_toggled({
            let slot = slot.clone();
            move |button| {
                with(&slot, |page| {
                    if page.show_hidden.replace(button.is_active()) != button.is_active() {
                        page.update();
                    }
                })
            }
        });
        self.mark_all.connect_clicked({
            let slot = slot.clone();
            move |_| {
                with(&slot, |page| {
                    let ids: Vec<String> = page.threads().into_iter().map(|item| item.id).collect();
                    page.model.done(&ids, false);
                })
            }
        });
        for (button, mute) in [(&self.done, false), (&self.mute, true)] {
            let slot = slot.clone();
            button.connect_clicked(move |_| {
                with(&slot, |page| {
                    if let Some(item) = page.table.locked() {
                        page.model.done(std::slice::from_ref(&item.id), mute);
                    }
                })
            });
        }
        self.open.connect_clicked({
            let slot = slot.clone();
            move |_| {
                with(&slot, |page| {
                    if let Some(item) = page.table.locked() {
                        page.model.open(&item.id);
                    }
                })
            }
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

    /// Takes every filter and the text away.
    fn reset(&self) {
        self.view.replace(NotificationView::default());
        self.text.replace(String::new());
        self.search.set_text("");
        self.menus_again();
        self.update();
    }

    fn only_repo(&self, repo: &str) {
        self.view.borrow_mut().repos = vec![repo.to_string()];
        self.menus_again();
        self.update();
    }

    fn menus_again(&self) {
        for options in [&self.reason_options, &self.repo_options] {
            options.replace(Vec::new());
        }
        for menu in [&self.reasons, &self.repos] {
            menu.options.replace(Vec::new());
        }
    }

    /// The threads the page lists: what the settings leave out is in them only while the toggle is on.
    fn visible(&self) -> Rc<Vec<Notification>> {
        if self.show_hidden.get() { self.model.items() } else { self.model.shown() }
    }

    /// What the chosen tab shows: the tab and the filters, then the text.
    fn threads(&self) -> Vec<Notification> {
        let mut view = self.view.borrow().clone();
        view.unread_only = self.tab.get() == Tab::Unread;
        view.participating_only = self.tab.get() == Tab::Participating;
        let text = self.text.borrow().trim().to_lowercase();
        let items = self.visible();
        view.filter(&items)
            .into_iter()
            .filter(|item| {
                text.is_empty() || item.title.to_lowercase().contains(&text) || item.repo.to_lowercase().contains(&text)
            })
            .collect()
    }

    fn buttons(&self) {
        let chosen = self.table.locked().is_some();
        for button in [&self.open, &self.done, &self.mute] {
            button.set_sensitive(chosen);
        }
        let told = self.picked.borrow().clone();
        if let Some(told) = told {
            told();
        }
    }

    /// The thread that is locked, if one is.
    pub fn locked(&self) -> Option<Notification> {
        self.table.locked()
    }

    /// Calls `f` when the locked thread changes or goes.
    pub fn connect_locked(&self, f: impl Fn() + 'static) {
        self.picked.replace(Some(Rc::new(f)));
    }

    fn offer_menus(&self, items: &[Notification]) {
        let mut reasons: Vec<String> = items.iter().map(|item| item.reason.clone()).collect();
        reasons.sort();
        reasons.dedup();
        let mut reasons: Options = reasons
            .into_iter()
            .map(|reason| {
                (
                    reason.clone(),
                    if reason.is_empty() {
                        tr("Other").to_string()
                    } else {
                        reason_label(&Notification { reason, ..items[0].clone() })
                    },
                )
            })
            .collect();
        reasons.sort_by_key(|(_, words)| words.to_lowercase());
        let mut names: Vec<String> = Vec::new();
        for item in items {
            if !names.contains(&item.repo) {
                names.push(item.repo.clone());
            }
        }
        let labels = repo_labels(&names);
        let mut repos: Options = names
            .iter()
            .map(|repo| (repo.clone(), labels.get(repo).cloned().unwrap_or_else(|| repo.clone())))
            .collect();
        repos.sort_by_key(|(_, label)| label.to_lowercase());
        let view = self.view.borrow().clone();
        let slot: Slot = Rc::new(RefCell::new(Rc::downgrade(&self.0)));
        let toggled = |apply: fn(&mut NotificationView, &str, bool)| {
            let slot = slot.clone();
            move |key: &str, on: bool| {
                with(&slot, |page| {
                    apply(&mut page.view.borrow_mut(), key, on);
                    page.update();
                })
            }
        };
        if *self.reason_options.borrow() != reasons || *self.repo_options.borrow() != repos {
            self.reasons.offer(
                &reasons,
                &view.reasons,
                toggled(|view, key, on| flip(&mut view.reasons, key.to_string(), on)),
            );
            self.repos.offer(&repos, &view.repos, toggled(|view, key, on| flip(&mut view.repos, key.to_string(), on)));
            self.reason_options.replace(reasons);
            self.repo_options.replace(repos);
        } else {
            // The same lists: only the counts on the buttons can have changed.
            self.reasons.offer(&self.reason_options.borrow(), &view.reasons, |_: &str, _: bool| {});
            self.repos.offer(&self.repo_options.borrow(), &view.repos, |_: &str, _: bool| {});
        }
    }

    /// Draws what the model holds. Cheap when nothing changed: the table only changes the lines that differ.
    pub fn update(&self) {
        let hidden = self.model.hidden_count();
        if hidden == 0 && self.show_hidden.get() {
            self.hidden.set_active(false);
        }
        self.hidden.set_visible(hidden > 0);
        self.hidden.set_label(&tr_f!("Show hidden ({count})", count = hidden));
        let items = self.visible();
        if !items.is_empty() {
            self.offer_menus(&items);
        }
        let unread = items.iter().filter(|item| item.unread).count();
        self.tabs[0].1.set_label(&tr_f!("_Unread {count}", count = unread));
        let shown = self.threads();
        let filtering = self.view.borrow().is_filtering() || !self.text.borrow().trim().is_empty();
        self.clear.set_visible(filtering);
        self.mark_all.set_sensitive(!shown.is_empty());
        let mut names: Vec<String> = Vec::new();
        for item in items.iter() {
            if !names.contains(&item.repo) {
                names.push(item.repo.clone());
            }
        }
        let grouped = if self.tab.get() == Tab::All {
            days(
                &glib::DateTime::now_local()
                    .unwrap_or_else(|_| glib::DateTime::from_unix_utc(glib::real_time() / 1_000_000).expect("a time")),
            )
        } else {
            None
        };
        let entries = flatten(&shown, grouped, &self.collapsed.borrow(), &repo_labels(&names), self.order.get());
        self.table.set(entries, self.order.get());
        if shown.is_empty() {
            let (title, description) = if !self.model.loaded() {
                (n_("Reading your notifications"), "")
            } else if self.tab.get() == Tab::Unread && !filtering {
                (n_("Nothing unread"), "")
            } else {
                (n_("No notification matches"), n_("Clear the filters to see more."))
            };
            self.none.set_title(&tr(title));
            self.none.set_description(Some(&tr(description)));
            self.pages.set_visible_child_name("none");
        } else {
            self.pages.set_visible_child_name("list");
        }
        let error = self.model.error();
        self.note.set_visible(error.is_some());
        self.note.set_label(error.as_deref().unwrap_or(""));
        self.buttons();
    }
}

impl std::ops::Deref for InboxPage {
    type Target = Parts;

    fn deref(&self) -> &Parts {
        &self.0
    }
}
