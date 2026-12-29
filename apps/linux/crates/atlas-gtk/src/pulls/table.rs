//! The pull request table: a header to sort by, and the lines of the groups below it, with a menu on the right button.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use atlas_github::pull_request::PullRequest;
use gtk::{gdk, gio, glib};

use super::look::{AVATAR_SIDE, CHECKS_WIDTH, NUMBER_WIDTH, REPO_WIDTH, REVIEW_WIDTH, UPDATED_WIDTH};
use super::row_view::{PullRow, text};
use super::rows::{Entry, Order, Sort};
use crate::i18n::{n_, tr};
use crate::lock::{self, Views};
use crate::menu;
use crate::splice::splice_store;

/// What the table asks the window to do.
#[derive(Clone)]
pub struct Callbacks {
    pub toggle_group: Rc<dyn Fn(&str)>,
    pub sort: Rc<dyn Fn(Sort)>,
    pub open_pull: Rc<dyn Fn(&PullRequest)>,
    pub show_in_graph: Rc<dyn Fn(&PullRequest)>,
    pub can_show: Rc<dyn Fn(&PullRequest) -> bool>,
    pub only_repo: Rc<dyn Fn(&str)>,
    pub only_author: Rc<dyn Fn(&str)>,
    /// The locked pull request changed, or went.
    pub locked: Rc<dyn Fn()>,
}

const COLUMNS: [(Sort, &str); 6] = [
    (Sort::Number, "#"),
    (Sort::Title, n_("Title")),
    (Sort::Repository, n_("Repository")),
    (Sort::Review, n_("Review")),
    (Sort::Checks, n_("Checks")),
    (Sort::Updated, n_("Updated")),
];

fn now_ms() -> i64 {
    glib::real_time() / 1000
}

#[derive(Clone)]
pub struct PullTable {
    root: gtk::Box,
    list: gtk::ListView,
    store: gio::ListStore,
    selection: gtk::SingleSelection,
    shown: Rc<RefCell<Vec<Entry>>>,
    heads: Rc<Vec<(Sort, gtk::Label)>>,
    views: Views<PullRow>,
    // The address of the locked pull request, the one the inspector shows: the lock stays on it while the list changes under it.
    // The selection of the list is only the highlight that follows the pointer and the keys.
    locked: Rc<RefCell<Option<String>>>,
    callbacks: Callbacks,
}

fn is_locked(entry: &Entry, locked: Option<&str>) -> bool {
    matches!(entry, Entry::Pull { pr, .. } if Some(pr.url.as_str()) == locked)
}

fn mark_rows(views: &Views<PullRow>, locked: Option<&str>) {
    views.each(|row| lock::mark(row, row.entry().is_some_and(|entry| is_locked(&entry, locked))));
}

fn header(callbacks: &Callbacks) -> (gtk::Box, Vec<(Sort, gtk::Label)>) {
    let row = gtk::Box::builder().spacing(8).margin_end(12).height_request(26).css_classes(["graph-header"]).build();
    let mut heads = Vec::new();
    let mut add = |sort: Sort, title: &str, width: i32, spacer_before: bool| {
        if spacer_before {
            row.append(&gtk::Box::builder().width_request(AVATAR_SIDE).build());
        }
        let label = text(width, &["dim-label", "heading"]);
        label.set_label(title);
        label.set_hexpand(width == 0);
        let click = gtk::GestureClick::new();
        click.connect_pressed({
            let sort_by = callbacks.sort.clone();
            move |_, _, _, _| sort_by(sort)
        });
        label.add_controller(click);
        label.set_cursor_from_name(Some("pointer"));
        row.append(&label);
        heads.push((sort, label));
    };
    add(Sort::Number, "#", NUMBER_WIDTH, false);
    add(Sort::Title, &tr("Title"), 0, true);
    add(Sort::Repository, &tr("Repository"), REPO_WIDTH, false);
    add(Sort::Review, &tr("Review"), REVIEW_WIDTH, false);
    add(Sort::Checks, &tr("Checks"), CHECKS_WIDTH, false);
    add(Sort::Updated, &tr("Updated"), UPDATED_WIDTH, false);
    if let Some((_, label)) = heads.first() {
        label.set_xalign(1.0);
    }
    if let Some((_, label)) = heads.last() {
        label.set_xalign(1.0);
    }
    (row, heads)
}

// Where the right button was pressed, as the line it was pressed on.
fn popup(row: &PullRow, pr: &PullRequest, local: bool, target: &Rc<RefCell<Option<PullRequest>>>, x: f64, y: f64) {
    target.replace(Some(pr.clone()));
    let menu = gio::Menu::new();
    let open = gio::Menu::new();
    open.append(Some(&crate::github::open_on()), Some("pr.open"));
    if local {
        open.append(Some(&tr("Show in Graph")), Some("pr.graph"));
    }
    let copy = gio::Menu::new();
    copy.append(Some(&tr("Copy Link")), Some("pr.copy-link"));
    copy.append(Some(&tr("Copy Reference")), Some("pr.copy-ref"));
    let narrow = gio::Menu::new();
    narrow.append(Some(&tr("Only This Repository")), Some("pr.only-repo"));
    narrow.append(Some(&tr("Only This Author")), Some("pr.only-author"));
    for section in [&open, &copy, &narrow] {
        menu.append_section(None, section);
    }
    let popover = gtk::PopoverMenu::from_model(Some(&menu));
    popover.set_parent(row);
    popover.set_has_arrow(false);
    popover.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
    popover.connect_closed(|popover| {
        let popover = popover.clone();
        glib::idle_add_local_once(move || popover.unparent());
    });
    popover.popup();
}

fn actions(list: &gtk::ListView, callbacks: &Callbacks, target: &Rc<RefCell<Option<PullRequest>>>) {
    let group = gio::SimpleActionGroup::new();
    let add = |name: &str, run: Box<dyn Fn(&PullRequest)>| {
        let action = gio::SimpleAction::new(name, None);
        let target = target.clone();
        action.connect_activate(move |_, _| {
            if let Some(pr) = target.borrow().as_ref() {
                run(pr);
            }
        });
        group.add_action(&action);
    };
    add(
        "open",
        Box::new({
            let f = callbacks.open_pull.clone();
            move |pr| f(pr)
        }),
    );
    add(
        "graph",
        Box::new({
            let f = callbacks.show_in_graph.clone();
            move |pr| f(pr)
        }),
    );
    add(
        "only-repo",
        Box::new({
            let f = callbacks.only_repo.clone();
            move |pr| f(&pr.repo)
        }),
    );
    add(
        "only-author",
        Box::new({
            let f = callbacks.only_author.clone();
            move |pr| f(&pr.author)
        }),
    );
    let board = list.clone();
    add(
        "copy-link",
        Box::new({
            let board = board.clone();
            move |pr| board.clipboard().set_text(&pr.url)
        }),
    );
    add("copy-ref", Box::new(move |pr| board.clipboard().set_text(&format!("{}#{}", pr.repo, pr.number))));
    list.insert_action_group("pr", Some(&group));
}

impl PullTable {
    pub fn new(callbacks: Callbacks) -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let shown: Rc<RefCell<Vec<Entry>>> = Rc::default();
        let target: Rc<RefCell<Option<PullRequest>>> = Rc::default();
        let locked: Rc<RefCell<Option<String>>> = Rc::default();
        let views: Views<PullRow> = Views::default();
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup({
            let (callbacks, target, views) = (callbacks.clone(), target.clone(), views.clone());
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let row = PullRow::new();
                views.add(&row);
                let left = gtk::GestureClick::builder().button(1).build();
                left.connect_pressed({
                    let (row, toggle) = (row.downgrade(), callbacks.toggle_group.clone());
                    move |_, presses, _, _| {
                        if presses == 1
                            && let Some(Entry::Heading { title, .. }) = row.upgrade().and_then(|row| row.entry())
                        {
                            toggle(&title);
                        }
                    }
                });
                row.add_controller(left);
                let right = gtk::GestureClick::builder().button(3).build();
                right.connect_pressed({
                    let (row, can_show, target) = (row.downgrade(), callbacks.can_show.clone(), target.clone());
                    move |_, _, x, y| {
                        if let Some(row) = row.upgrade()
                            && let Some(Entry::Pull { pr, .. }) = row.entry()
                        {
                            popup(&row, &pr, can_show(&pr), &target, x, y);
                        }
                    }
                });
                row.add_controller(right);
                item.set_child(Some(&row));
            }
        });
        factory.connect_bind({
            let locked = locked.clone();
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let (Some(row), Some(object)) =
                    (item.child().and_downcast::<PullRow>(), item.item().and_downcast::<glib::BoxedAnyObject>())
                else {
                    return;
                };
                let entry = object.borrow::<Entry>().clone();
                item.set_selectable(matches!(entry, Entry::Pull { .. }));
                item.set_activatable(matches!(entry, Entry::Pull { .. }));
                row.bind(&entry, now_ms());
                lock::mark(&row, is_locked(&entry, locked.borrow().as_deref()));
            }
        });
        // A press on a line, or Return on it, locks it: the inspector shows that pull request.
        let list = gtk::ListView::builder()
            .model(&selection)
            .factory(&factory)
            .single_click_activate(true)
            .css_classes(["pull-list"])
            .build();
        // The Menu key opens the menu of the highlighted line, just under it, near its left edge.
        menu::on_menu_key(&list, {
            let (list, can_show, target) = (list.downgrade(), callbacks.can_show.clone(), target.clone());
            move || {
                let Some(list) = list.upgrade() else { return };
                let Some(row) =
                    menu::selected_row(&list).and_then(|wrapper| wrapper.first_child()).and_downcast::<PullRow>()
                else {
                    return;
                };
                if let Some(Entry::Pull { pr, .. }) = row.entry() {
                    popup(&row, &pr, can_show(&pr), &target, 120.0, f64::from(row.height()));
                }
            }
        });
        list.connect_activate({
            let (shown, locked, views, changed) =
                (shown.clone(), locked.clone(), views.clone(), callbacks.locked.clone());
            move |_, position| {
                let url = match shown.borrow().get(position as usize) {
                    Some(Entry::Pull { pr, .. }) => pr.url.clone(),
                    _ => return,
                };
                if locked.borrow().as_deref() == Some(url.as_str()) {
                    return;
                }
                locked.replace(Some(url));
                mark_rows(&views, locked.borrow().as_deref());
                changed();
            }
        });
        actions(&list, &callbacks, &target);
        let scroll =
            gtk::ScrolledWindow::builder().child(&list).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
        let (head, heads) = header(&callbacks);
        let root = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        root.append(&head);
        root.append(&scroll);
        Self { root, list, store, selection, shown, heads: Rc::new(heads), views, locked, callbacks }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Puts the keyboard on the list.
    pub fn focus(&self) {
        self.list.grab_focus();
    }

    /// Locks the pull request with this address if the list shows it, and brings its row into view.
    pub fn lock_url(&self, url: &str) -> bool {
        let Some(at) = self.shown.borrow().iter().position(|entry| is_locked(entry, Some(url))) else { return false };
        self.locked.replace(Some(url.to_string()));
        self.selection.set_selected(at as u32);
        mark_rows(&self.views, Some(url));
        (self.callbacks.locked)();
        self.list.scroll_to(at as u32, gtk::ListScrollFlags::NONE, None);
        true
    }

    /// The pull request that is locked, if one is.
    pub fn locked(&self) -> Option<PullRequest> {
        let url = self.locked.borrow().clone()?;
        self.shown.borrow().iter().find_map(|entry| match entry {
            Entry::Pull { pr, .. } if pr.url == url => Some(PullRequest::clone(pr)),
            _ => None,
        })
    }

    /// Shows `entries`, changing only the lines that differ so that the list keeps its place, keeps the highlight and the lock on their
    /// pull requests, and marks the sorting column.
    pub fn set(&self, entries: Vec<Entry>, order: Order) {
        let cursor = match self.shown.borrow().get(self.selection.selected() as usize) {
            Some(Entry::Pull { pr, .. }) => Some(pr.url.clone()),
            _ => None,
        };
        let kept = self.locked.borrow().clone();
        splice_store(&self.store, &mut self.shown.borrow_mut(), entries);
        let at = |url: &Option<String>| {
            url.as_ref().and_then(|url| {
                self.shown.borrow().iter().position(|entry| matches!(entry, Entry::Pull { pr, .. } if pr.url == *url))
            })
        };
        self.selection.set_selected(at(&cursor).map_or(gtk::INVALID_LIST_POSITION, |at| at as u32));
        if kept.is_some() && at(&kept).is_none() {
            self.locked.replace(None);
            (self.callbacks.locked)();
        }
        mark_rows(&self.views, self.locked.borrow().as_deref());
        for (sort, label) in self.heads.iter() {
            let base = COLUMNS.iter().find(|(known, _)| known == sort).map_or(String::new(), |(_, title)| tr(title));
            label.set_label(&if *sort == order.sort {
                format!("{base} {}", if order.ascending { "\u{2191}" } else { "\u{2193}" })
            } else {
                base.to_string()
            });
        }
    }
}
