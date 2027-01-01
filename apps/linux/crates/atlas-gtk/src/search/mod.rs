//! The Search page: a box and the options of a search of the whole history, and the commits that match. Pressing a hit, or Return on it,
//! shows its commit in the graph.

mod hit_row;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use atlas_core::search_model::{
    DateRange, SearchHit, SearchMode, SearchQuery, SearchResult, describe_search, describe_search_foot,
};
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::cursor::Cursor;
use crate::graph::MAX_WIDTH;
use crate::i18n::tr;
use crate::menu::{self, Item, Sections};
use crate::panels::focus_first_row;
use crate::splice::splice_store;

type Ask = RefCell<Option<Box<dyn Fn(SearchQuery)>>>;
type Reveal = RefCell<Option<Box<dyn Fn(String)>>>;

/// How long the page waits after the last keystroke before it searches.
const DELAY: Duration = Duration::from_millis(450);

#[derive(Clone)]
pub struct SearchPage(Rc<Inner>);

struct Inner {
    widget: gtk::Box,
    text: gtk::SearchEntry,
    modes: Vec<(SearchMode, gtk::ToggleButton)>,
    case: gtk::ToggleButton,
    regex: gtk::ToggleButton,
    author: gtk::Entry,
    path: gtk::Entry,
    range: gtk::DropDown,
    line: gtk::Label,
    foot: gtk::Label,
    stack: gtk::Stack,
    message: adw::StatusPage,
    store: gtk::gio::ListStore,
    selection: gtk::SingleSelection,
    list: gtk::ListView,
    shown: RefCell<Vec<SearchHit>>,
    // The query the hits are for, and what was found.
    result: RefCell<Option<(SearchQuery, SearchResult)>>,
    cursor: Rc<Cursor>,
    loaded: Cell<usize>,
    busy: Cell<bool>,
    // Counts the changes of the box, so that only the last one of a burst searches.
    typed: Cell<u64>,
    quiet: Cell<bool>,
    ask: Ask,
    reveal: Reveal,
}

fn icon_label(text: &str, tip: &str) -> gtk::ToggleButton {
    gtk::ToggleButton::builder().label(text).tooltip_text(tip).build()
}

impl SearchPage {
    pub fn new() -> Self {
        let text = gtk::SearchEntry::builder()
            .hexpand(true)
            .placeholder_text(tr("Search the whole history"))
            .search_delay(0)
            .build();
        let modes_box = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
        let mut modes = Vec::new();
        let mut first: Option<gtk::ToggleButton> = None;
        for mode in SearchMode::ALL {
            let button = icon_label(&tr(mode.label()), &tr(mode.note()));
            button.set_active(mode == SearchMode::Message);
            if let Some(first) = &first {
                button.set_group(Some(first));
            } else {
                first = Some(button.clone());
            }
            modes_box.append(&button);
            modes.push((mode, button));
        }
        let case = icon_label("Aa", &tr("Match case"));
        let regex = icon_label(".*", &tr("Regular expression"));
        let switches = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
        switches.append(&case);
        switches.append(&regex);
        let author = gtk::Entry::builder()
            .placeholder_text(tr("Author"))
            .width_chars(14)
            .hexpand(true)
            .tooltip_text(tr("Only commits by this author"))
            .build();
        let path = gtk::Entry::builder()
            .placeholder_text(tr("Path"))
            .width_chars(14)
            .hexpand(true)
            .tooltip_text(tr("Only commits that touched this path"))
            .build();
        let labels: Vec<String> = DateRange::ALL.iter().map(|range| tr(range.label())).collect();
        let range = gtk::DropDown::builder()
            .model(&gtk::StringList::new(&labels.iter().map(String::as_str).collect::<Vec<_>>()))
            .tooltip_text(tr("Only commits from this time"))
            .build();

        let top = gtk::Box::builder().spacing(8).build();
        top.append(&text);
        top.append(&switches);
        let options = gtk::Box::builder().spacing(8).build();
        options.append(&modes_box);
        for part in [&author, &path] {
            options.append(part);
        }
        options.append(&range);
        let bar = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .margin_start(14)
            .margin_end(14)
            .margin_top(10)
            .margin_bottom(6)
            .build();
        bar.append(&top);
        bar.append(&options);
        let line = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .margin_start(14)
            .margin_end(14)
            .margin_bottom(6)
            .css_classes(["dim-label"])
            .build();

        let store = gtk::gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let factory = gtk::SignalListItemFactory::new();
        let list = gtk::ListView::builder().model(&selection).factory(&factory).single_click_activate(true).build();
        list.add_css_class("changes-list");
        let scroller =
            gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        let clamp = adw::Clamp::builder()
            .unit(adw::LengthUnit::Px)
            .maximum_size(MAX_WIDTH)
            .tightening_threshold(MAX_WIDTH)
            .child(&scroller)
            .build();
        let message = adw::StatusPage::builder().icon_name("system-search-symbolic").build();
        let stack = gtk::Stack::builder().vexpand(true).build();
        stack.add_named(&clamp, Some("list"));
        stack.add_named(&message, Some("message"));
        let foot = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .margin_start(14)
            .margin_end(14)
            .margin_top(6)
            .margin_bottom(6)
            .css_classes(["dim-label"])
            .build();

        let widget = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        for part in [bar.upcast::<gtk::Widget>(), line.clone().upcast(), stack.clone().upcast(), foot.clone().upcast()]
        {
            widget.append(&part);
        }
        let page = SearchPage(Rc::new(Inner {
            widget,
            text,
            modes,
            case,
            regex,
            author,
            path,
            range,
            line,
            foot,
            stack,
            message,
            store,
            selection,
            list,
            shown: RefCell::default(),
            result: RefCell::default(),
            cursor: Cursor::new(),
            loaded: Cell::new(0),
            busy: Cell::new(false),
            typed: Cell::new(0),
            quiet: Cell::new(false),
            ask: RefCell::default(),
            reveal: RefCell::default(),
        }));
        page.wire(&factory);
        page.refresh();
        page
    }

    fn wire(&self, factory: &gtk::SignalListItemFactory) {
        let inner = &self.0;
        let weak = Rc::downgrade(&self.0);
        factory.connect_bind({
            let weak = weak.clone();
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() else { return };
                let hit = object.borrow::<SearchHit>().clone();
                let Some(inner) = weak.upgrade() else { return };
                let query = inner.result.borrow().as_ref().map(|(query, _)| query.clone()).unwrap_or_default();
                let child = hit_row::build(&hit, &query);
                let (weak, parent) = (weak.clone(), child.clone().upcast::<gtk::Widget>());
                menu::on_right_click(&child, move |x, y| {
                    if let Some(inner) = weak.upgrade() {
                        menu::show(&parent, SearchPage(inner).sections(&hit, &parent), Some((x, y)));
                    }
                });
                item.set_child(Some(&child));
            }
        });
        inner.list.connect_activate({
            let page = self.clone();
            move |_, position| {
                let hit = page.0.shown.borrow().get(position as usize).cloned();
                if let Some(hit) = hit {
                    page.show_in_graph(&hit.hash);
                }
            }
        });
        inner.cursor.watch(&inner.selection, {
            let weak = weak.clone();
            move |position| {
                weak.upgrade().and_then(|inner| inner.shown.borrow().get(position as usize).map(|hit| hit.hash.clone()))
            }
        });
        menu::on_menu_key(&inner.list, {
            let page = self.clone();
            move || page.open_menu()
        });
        // What is typed searches after a pause, Return at once; a switch or a mode searches at once.
        inner.text.connect_search_changed({
            let page = self.clone();
            move |_| page.later()
        });
        inner.text.connect_activate({
            let page = self.clone();
            move |_| page.run()
        });
        for entry in [&inner.author, &inner.path] {
            entry.connect_changed({
                let page = self.clone();
                move |_| page.later()
            });
            entry.connect_activate({
                let page = self.clone();
                move |_| page.run()
            });
        }
        let again = {
            let page = self.clone();
            move || page.run_if_asked()
        };
        for (_, button) in &inner.modes {
            button.connect_toggled({
                let again = again.clone();
                move |button| {
                    if button.is_active() {
                        again();
                    }
                }
            });
        }
        for button in [&inner.case, &inner.regex] {
            button.connect_toggled({
                let again = again.clone();
                move |_| again()
            });
        }
        inner.range.connect_selected_notify({
            let again = again.clone();
            move |_| again()
        });
        // Down from the box goes to the hits.
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let page = self.clone();
            move |_, key, _, _| {
                if key == gdk::Key::Down && !page.0.shown.borrow().is_empty() {
                    page.focus_list();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        });
        inner.text.add_controller(keys);
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    /// Called with each query to run, off the UI thread.
    pub fn connect_ask(&self, f: impl Fn(SearchQuery) + 'static) {
        *self.0.ask.borrow_mut() = Some(Box::new(f));
    }

    /// Called with the hash of a commit that should be shown in the graph.
    pub fn connect_reveal(&self, f: impl Fn(String) + 'static) {
        *self.0.reveal.borrow_mut() = Some(Box::new(f));
    }

    /// Puts the keyboard in the box.
    pub fn focus(&self) -> bool {
        self.0.text.grab_focus()
    }

    pub fn focus_list(&self) -> bool {
        focus_first_row(&self.0.list, &self.0.selection, |_| true)
    }

    /// How many commits the graph has loaded, which the line under the box compares the search with.
    pub fn set_loaded(&self, loaded: usize) {
        if self.0.loaded.replace(loaded) != loaded {
            self.refresh();
        }
    }

    fn query(&self) -> SearchQuery {
        let inner = &self.0;
        let mode =
            inner.modes.iter().find(|(_, button)| button.is_active()).map_or(SearchMode::Message, |(mode, _)| *mode);
        let some = |entry: &gtk::Entry| Some(entry.text().trim().to_string()).filter(|text| !text.is_empty());
        SearchQuery {
            text: inner.text.text().to_string(),
            mode,
            match_case: inner.case.is_active(),
            regex: inner.regex.is_active(),
            author: some(&inner.author),
            range: DateRange::ALL.get(inner.range.selected() as usize).copied().unwrap_or_default(),
            path: some(&inner.path),
            // The search looks where the graph looks: the branches, remotes and tags it includes.
            scope: crate::settings::shared().graph_filter(),
        }
    }

    // A change of the box or a filter: it searches once the typing pauses.
    fn later(&self) {
        let inner = &self.0;
        if inner.quiet.get() {
            return;
        }
        let at = inner.typed.get() + 1;
        inner.typed.set(at);
        let weak = Rc::downgrade(&self.0);
        glib::timeout_add_local_once(DELAY, move || {
            if let Some(inner) = weak.upgrade().filter(|inner| inner.typed.get() == at) {
                SearchPage(inner).run();
            }
        });
    }

    // A switch or a mode: it searches again at once, when there is something to look for.
    fn run_if_asked(&self) {
        if !self.0.quiet.get() && !self.0.text.text().trim().is_empty() {
            self.run();
        } else {
            self.refresh();
        }
    }

    fn run(&self) {
        let inner = &self.0;
        // Whatever was waiting for a pause is overtaken.
        inner.typed.set(inner.typed.get() + 1);
        let query = self.query();
        if query.text.trim().is_empty() {
            inner.busy.set(false);
            inner.result.take();
            return self.refresh();
        }
        inner.busy.set(true);
        self.refresh();
        if let Some(f) = inner.ask.borrow().as_ref() {
            f(query);
        }
    }

    /// What was found for `query`. It is dropped when the box has moved on to another query meanwhile.
    pub fn show(&self, query: SearchQuery, result: SearchResult) {
        if self.query() != query {
            return;
        }
        self.0.busy.set(false);
        // The rows draw the marks of the query: another query draws them again.
        if self.0.result.borrow().as_ref().is_none_or(|(old, _)| *old != query) {
            self.0.shown.borrow_mut().clear();
            self.0.store.remove_all();
        }
        self.0.result.replace(Some((query, result)));
        self.refresh();
    }

    fn refresh(&self) {
        let inner = &self.0;
        let result = inner.result.borrow().clone();
        let loaded = inner.loaded.get();
        let hits = result
            .as_ref()
            .map(|(_, result)| result.hits.clone())
            .filter(|hits| !hits.is_empty() && result.as_ref().is_some_and(|(_, found)| found.error.is_none()))
            .unwrap_or_default();
        inner.line.set_label(&describe_search(result.as_ref().map(|(_, found)| found), loaded, inner.busy.get()));
        inner.foot.set_label(&describe_search_foot(result.as_ref().map(|(_, found)| found)));
        inner.foot.set_visible(!hits.is_empty());
        if hits.is_empty() {
            let query = self.query();
            let (title, text) = match &result {
                _ if query.text.trim().is_empty() => {
                    (tr("Search the whole history").to_string(), tr(query.mode.note()))
                }
                None => (tr("Searching...").to_string(), tr("Looking through the whole history.").to_string()),
                Some((_, found)) => match &found.error {
                    Some(error) => (tr("This search cannot run").to_string(), error.clone()),
                    None => (tr("No commits match").to_string(), describe_search(Some(found), loaded, false)),
                },
            };
            inner.message.set_title(&title);
            inner.message.set_description(Some(&text));
            inner.stack.set_visible_child_name("message");
            inner.cursor.set(None);
            inner.shown.borrow_mut().clear();
            inner.store.remove_all();
            return;
        }
        inner.stack.set_visible_child_name("list");
        inner.cursor.hush();
        splice_store(&inner.store, &mut inner.shown.borrow_mut(), hits);
        let shown = inner.shown.borrow();
        inner.cursor.restore(&inner.selection, |hash| shown.iter().position(|hit| hit.hash == hash));
        drop(shown);
        let page = self.clone();
        glib::idle_add_local_once(move || {
            let shown = page.0.shown.borrow();
            page.0.cursor.restore(&page.0.selection, |hash| shown.iter().position(|hit| hit.hash == hash));
            drop(shown);
            page.0.cursor.unhush();
        });
    }

    fn show_in_graph(&self, hash: &str) {
        if let Some(f) = self.0.reveal.borrow().as_ref() {
            f(hash.to_string());
        }
    }

    fn open_menu(&self) {
        let inner = &self.0;
        let hit = inner.shown.borrow().get(inner.selection.selected() as usize).cloned();
        let (Some(hit), Some(widget)) = (hit, menu::selected_row(&inner.list)) else { return };
        menu::show(&widget, self.sections(&hit, &widget), None);
    }

    fn sections(&self, hit: &SearchHit, parent: &gtk::Widget) -> Sections {
        let (page, hash, weak) = (self.clone(), hit.hash.clone(), parent.downgrade());
        let copied = hit.hash.clone();
        vec![vec![
            Item::new(tr("Show in Graph"), move || page.show_in_graph(&hash)).into(),
            Item::new(tr("Copy Hash"), move || {
                if let Some(parent) = weak.upgrade() {
                    menu::copy(&parent, &copied);
                }
            })
            .into(),
        ]]
    }
}
