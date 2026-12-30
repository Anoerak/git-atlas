//! The two buttons at the end of the graph's header: which branches are drawn, and the view options. The popovers are made when they
//! open, so that they show what the settings and the repository say at that moment.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::graph_filter::BranchFilter;

use crate::i18n::{tr, tr_f, trc};
use crate::icons;
use crate::settings::{self, RUN_MAX, RUN_MIN};

#[derive(Default)]
struct Names {
    branches: Vec<String>,
    remotes: Vec<String>,
}

type Changed = Rc<RefCell<Option<Rc<dyn Fn(BranchFilter)>>>>;

struct State {
    names: RefCell<Names>,
    filter: RefCell<BranchFilter>,
    changed: Changed,
}

#[derive(Clone)]
pub struct Chips {
    widget: gtk::Box,
    label: gtk::Label,
    state: Rc<State>,
}

// The filter after a branch is ticked or unticked, read when the box is pressed: the popover stays open while the graph is read again,
// so the list it was made with is out of date by the second tick. Nothing ticked means all of them.
fn ticked(filter: &BranchFilter, name: &str, on: bool) -> BranchFilter {
    let mut names: Vec<String> = match filter {
        BranchFilter::Only(names) => names.clone(),
        BranchFilter::All => Vec::new(),
    };
    names.retain(|each| each != name);
    if on {
        names.push(name.to_string());
    }
    if names.is_empty() { BranchFilter::All } else { BranchFilter::Only(names) }
}

// What the chip says: all of them, the one that is picked, or how many of how many.
fn chip_text(filter: &BranchFilter, total: usize) -> String {
    match filter {
        BranchFilter::All => tr("Branches: All"),
        BranchFilter::Only(names) => match names.as_slice() {
            [one] => tr_f!("Branches: {name}", name = one),
            many => tr_f!("Branches: {count} of {total}", count = many.len(), total = total),
        },
    }
}

fn save() {
    if let Err(message) = settings::shared().save() {
        eprintln!("git-atlas: could not save the settings: {message}");
    }
}

fn check(label: &str, tip: &str, on: bool, set: impl Fn(bool) + 'static) -> gtk::CheckButton {
    let button = gtk::CheckButton::builder().label(label).active(on).build();
    if !tip.is_empty() {
        button.set_tooltip_text(Some(tip));
    }
    button.connect_toggled(move |button| {
        set(button.is_active());
        save();
    });
    button
}

fn heading(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).css_classes(["dim-label", "caption-heading"]).margin_top(4).build()
}

fn column() -> gtk::Box {
    gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(4)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build()
}

fn options_popover() -> gtk::Popover {
    let settings = settings::shared();
    let body = column();
    body.append(&heading(&trc("view options", "Show").to_uppercase()));
    body.append(&check(&tr("Remote branches"), "", settings.remotes(), {
        let s = settings.clone();
        move |on| s.set_remotes(on)
    }));
    body.append(&check(&tr("Tags"), "", settings.tags(), {
        let s = settings.clone();
        move |on| s.set_tags(on)
    }));
    body.append(&check(&tr("Stashes"), "", settings.stashes(), {
        let s = settings.clone();
        move |on| s.set_stashes(on)
    }));
    body.append(&check(
        &tr("First-parent only"),
        &tr("Hides commits that were merged in from other branches"),
        settings.first_parent(),
        {
            let s = settings.clone();
            move |on| s.set_first_parent(on)
        },
    ));
    body.append(&heading(&trc("view options", "List").to_uppercase()));
    let runs = settings.collapse_runs();
    body.append(&check(
        &tr("Collapse plain commits"),
        &tr("Folds runs with no branch, tag or merge into one line"),
        runs,
        {
            let s = settings.clone();
            move |on| s.set_collapse_runs(on)
        },
    ));
    let spin = gtk::SpinButton::with_range(f64::from(RUN_MIN), f64::from(RUN_MAX), 1.0);
    spin.set_value(f64::from(settings.run_length()));
    spin.set_sensitive(runs);
    spin.connect_value_changed({
        let settings = settings.clone();
        move |spin| {
            settings.set_run_length(spin.value() as u32);
            save();
        }
    });
    settings.bind_property("collapse-runs", &spin, "sensitive").sync_create().build();
    let row = gtk::Box::builder().spacing(8).margin_start(26).build();
    row.append(&gtk::Label::builder().label(tr("Fold runs of")).xalign(0.0).hexpand(true).build());
    row.append(&spin);
    row.append(&gtk::Label::new(Some(&tr("or more"))));
    body.append(&row);
    body.append(&check(
        &tr("Date headings"),
        &tr("Today, Yesterday, Last 7 days, then by month"),
        settings.date_headings(),
        {
            let s = settings.clone();
            move |on| s.set_date_headings(on)
        },
    ));
    gtk::Popover::builder().child(&body).build()
}

impl Chips {
    pub fn new() -> Self {
        let state = Rc::new(State { names: RefCell::default(), filter: RefCell::default(), changed: Rc::default() });
        let label = gtk::Label::new(Some(&tr("Branches: All")));
        let inside = gtk::Box::builder().spacing(6).build();
        inside.append(&icons::image(icons::BRANCH, 12));
        inside.append(&label);
        let branches = gtk::MenuButton::builder()
            .child(&inside)
            .tooltip_text(tr("The branches the graph draws"))
            .css_classes(["flat", "graph-chip"])
            .build();
        branches.set_create_popup_func({
            let state = state.clone();
            move |button| button.set_popover(Some(&branches_popover(&state)))
        });
        let options = gtk::MenuButton::builder()
            .icon_name(icons::VIEW_OPTIONS)
            .tooltip_text(tr("View options"))
            .css_classes(["flat", "graph-chip"])
            .build();
        options.set_create_popup_func(|button| button.set_popover(Some(&options_popover())));
        let widget = gtk::Box::builder().spacing(2).valign(gtk::Align::Center).build();
        widget.append(&branches);
        widget.append(&options);
        Self { widget, label, state }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.widget
    }

    /// Called with what the user picked in the list of branches.
    pub fn connect_changed(&self, f: impl Fn(BranchFilter) + 'static) {
        self.state.changed.replace(Some(Rc::new(f)));
    }

    /// The branches and remote branches the list offers, and the filter now in force.
    pub fn set(&self, branches: Vec<String>, remotes: Vec<String>, filter: &BranchFilter) {
        let total = branches.len() + remotes.len();
        self.state.names.replace(Names { branches, remotes });
        self.state.filter.replace(filter.clone());
        self.label.set_label(&chip_text(filter, total));
    }
}

fn branches_popover(state: &Rc<State>) -> gtk::Popover {
    let body = column();
    let (names, filter) = (state.names.borrow(), state.filter.borrow().clone());
    let send = {
        let changed = state.changed.clone();
        move |filter: BranchFilter| {
            if let Some(f) = changed.borrow().clone() {
                f(filter);
            }
        }
    };
    let all = gtk::Button::builder().label(tr("All branches")).css_classes(["flat"]).halign(gtk::Align::Start).build();
    // A command, not a tick: it closes the popover, so that no box is left showing a choice that is gone.
    let popover = gtk::Popover::new();
    all.connect_clicked({
        let (send, popover) = (send.clone(), popover.clone());
        move |_| {
            send(BranchFilter::All);
            popover.popdown();
        }
    });
    body.append(&all);
    // Ticking picks the branches the graph is limited to; with none ticked it draws them all.
    let picked: Vec<String> = match &filter {
        BranchFilter::Only(names) => names.clone(),
        BranchFilter::All => Vec::new(),
    };
    let list = column();
    list.set_margin_top(0);
    list.set_margin_bottom(0);
    list.set_margin_start(0);
    list.set_margin_end(0);
    let add = |list: &gtk::Box, name: &String| {
        let button = gtk::CheckButton::builder().label(name).active(picked.contains(name)).build();
        button.connect_toggled({
            let (state, name, send) = (state.clone(), name.clone(), send.clone());
            move |button| {
                // The borrow ends before the filter is sent: the graph is read again, and the chip stores the new filter.
                let next = ticked(&state.filter.borrow(), &name, button.is_active());
                send(next);
            }
        });
        list.append(&button);
    };
    names.branches.iter().for_each(|name| add(&list, name));
    if !names.remotes.is_empty() {
        list.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        names.remotes.iter().for_each(|name| add(&list, name));
    }
    body.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(360)
        .child(&list)
        .build();
    body.append(&scroller);
    popover.set_child(Some(&body));
    popover
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only(names: &[&str]) -> BranchFilter {
        BranchFilter::Only(names.iter().map(|name| name.to_string()).collect())
    }

    #[test]
    fn ticking_adds_to_what_is_picked_now_and_nothing_ticked_means_all() {
        assert_eq!(ticked(&BranchFilter::All, "main", true), only(&["main"]));
        assert_eq!(ticked(&only(&["main"]), "dev", true), only(&["main", "dev"]));
        assert_eq!(ticked(&only(&["main", "dev"]), "main", false), only(&["dev"]));
        assert_eq!(ticked(&only(&["dev"]), "dev", false), BranchFilter::All);
        assert_eq!(ticked(&only(&["main"]), "main", true), only(&["main"]), "ticking twice does not list it twice");
    }

    #[test]
    fn the_chip_says_all_the_one_picked_or_how_many_of_how_many() {
        assert_eq!(chip_text(&BranchFilter::All, 12), "Branches: All");
        assert_eq!(chip_text(&only(&["main"]), 12), "Branches: main");
        assert_eq!(chip_text(&only(&["main", "dev"]), 12), "Branches: 2 of 12");
        assert_eq!(chip_text(&only(&[]), 12), "Branches: 0 of 12");
    }
}
