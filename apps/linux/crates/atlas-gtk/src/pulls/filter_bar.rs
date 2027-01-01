//! The bar above the table: the search text, a menu for each thing to filter by, and the switch for what needs attention.

use std::cell::RefCell;
use std::rc::Rc;

use crate::i18n::{n_, tr};
use adw::prelude::*;
use atlas_github::pr_view::PrView;
use atlas_github::pull_request::{ChecksState, PullRequest};
use atlas_github::pull_request_state::PrState;
use atlas_github::repo_names::repo_labels;

use super::look::state_word;

type Changed = Rc<dyn Fn()>;
// The key a menu line stands for and the words it shows.
pub(crate) type Options = Vec<(String, String)>;

struct State {
    view: RefCell<PrView>,
    text: RefCell<String>,
    repos: RefCell<Options>,
    authors: RefCell<Options>,
    changed: Changed,
}

#[derive(Clone)]
pub struct FilterBar {
    scroller: gtk::ScrolledWindow,
    state: Rc<State>,
    search: gtk::SearchEntry,
    attention: gtk::ToggleButton,
    clear: gtk::Button,
    repos: MenuFilter,
    authors: MenuFilter,
    states: MenuFilter,
    checks: MenuFilter,
}

// One button that opens a list of check boxes.
#[derive(Clone)]
pub(crate) struct MenuFilter {
    pub(crate) button: gtk::MenuButton,
    title: &'static str,
    pub(crate) options: Rc<RefCell<Options>>,
}

fn checks_words(state: ChecksState) -> &'static str {
    match state {
        ChecksState::Success => n_("Passing"),
        ChecksState::Failure => n_("Failing"),
        ChecksState::Pending => n_("Running"),
        ChecksState::None => n_("No checks"),
    }
}

impl MenuFilter {
    pub(crate) fn new(title: &'static str) -> Self {
        let button = gtk::MenuButton::builder().label(tr(title)).css_classes(["flat"]).build();
        Self { button, title, options: Rc::default() }
    }

    // Rebuilds the list when the options changed: an open popover is left alone while they are the same.
    pub(crate) fn offer(&self, options: &Options, selected: &[String], toggled: impl Fn(&str, bool) + Clone + 'static) {
        let same = *self.options.borrow() == *options;
        self.button.set_label(&if selected.is_empty() {
            tr(self.title)
        } else {
            format!("{} ({})", tr(self.title), selected.len())
        });
        if same {
            return;
        }
        self.options.replace(options.clone());
        let list = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .margin_top(6)
            .margin_bottom(6)
            .margin_start(8)
            .margin_end(8)
            .build();
        for (key, words) in options {
            let check = gtk::CheckButton::builder().label(words).active(selected.contains(key)).build();
            let (key, toggled) = (key.clone(), toggled.clone());
            check.connect_toggled(move |check| toggled(&key, check.is_active()));
            list.append(&check);
        }
        let scroll = gtk::ScrolledWindow::builder()
            .child(&list)
            .propagate_natural_height(true)
            .max_content_height(320)
            .min_content_width(200)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build();
        self.button.set_popover(Some(&gtk::Popover::builder().child(&scroll).build()));
        self.button.set_sensitive(!options.is_empty());
    }
}

pub(crate) fn flip<T: PartialEq>(list: &mut Vec<T>, value: T, on: bool) {
    list.retain(|known| *known != value);
    if on {
        list.push(value);
    }
}

impl FilterBar {
    pub fn new(changed: Changed) -> Self {
        let state = Rc::new(State {
            view: RefCell::default(),
            text: RefCell::default(),
            repos: RefCell::default(),
            authors: RefCell::default(),
            changed,
        });
        let root = gtk::Box::builder()
            .spacing(4)
            .margin_start(8)
            .margin_end(8)
            .css_classes(["changes-bar", "filter-row"])
            .build();
        let (repos, authors, states, checks) = (
            MenuFilter::new(n_("Repository")),
            MenuFilter::new(n_("Author")),
            MenuFilter::new(n_("State")),
            MenuFilter::new(n_("Checks")),
        );
        let attention = gtk::ToggleButton::builder().label(tr("Needs attention")).css_classes(["flat"]).build();
        let clear = gtk::Button::builder().label(tr("Clear")).css_classes(["flat"]).visible(false).build();
        let search = gtk::SearchEntry::builder()
            .placeholder_text(tr("Filter by title or number"))
            .hexpand(true)
            .halign(gtk::Align::End)
            .width_chars(24)
            .max_width_chars(28)
            .build();
        for widget in [
            repos.button.clone().upcast::<gtk::Widget>(),
            authors.button.clone().upcast(),
            states.button.clone().upcast(),
            checks.button.clone().upcast(),
            attention.clone().upcast(),
            clear.clone().upcast(),
            search.clone().upcast(),
        ] {
            root.append(&widget);
        }
        // A narrow window scrolls the bar sideways instead of making the window wider than the screen.
        let scroller = gtk::ScrolledWindow::builder()
            .child(&root)
            .hscrollbar_policy(gtk::PolicyType::Automatic)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .min_content_width(0)
            .build();
        let bar = Self { scroller, state, search, attention, clear, repos, authors, states, checks };
        bar.wire();
        bar
    }

    fn wire(&self) {
        let (state, this) = (self.state.clone(), self.clone());
        self.attention.connect_toggled({
            let (state, this) = (state.clone(), this.clone());
            move |button| {
                if state.view.borrow().attention_only != button.is_active() {
                    state.view.borrow_mut().attention_only = button.is_active();
                    this.changed();
                }
            }
        });
        self.search.connect_search_changed({
            let (state, this) = (state.clone(), this.clone());
            move |entry| {
                if *state.text.borrow() != entry.text().as_str() {
                    state.text.replace(entry.text().to_string());
                    this.changed();
                }
            }
        });
        self.clear.connect_clicked({
            let this = this.clone();
            move |_| this.reset()
        });
    }

    fn changed(&self) {
        self.clear.set_visible(self.state.view.borrow().is_filtering() || !self.state.text.borrow().is_empty());
        (self.state.changed)();
    }

    /// Takes every filter and the text away.
    pub fn reset(&self) {
        self.state.view.replace(PrView::default());
        self.state.text.replace(String::new());
        self.attention.set_active(false);
        self.search.set_text("");
        // The check boxes of the open menus are made again from the options.
        for menu in [&self.repos, &self.authors, &self.states, &self.checks] {
            menu.options.replace(Vec::new());
        }
        self.changed();
    }

    /// Puts the keyboard in the search field.
    pub fn focus_search(&self) {
        self.search.grab_focus();
    }

    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.scroller
    }

    pub fn view(&self) -> PrView {
        self.state.view.borrow().clone()
    }

    pub fn text(&self) -> String {
        self.state.text.borrow().clone()
    }

    /// Makes `repo` the only repository shown.
    pub fn only_repo(&self, repo: &str) {
        self.state.view.borrow_mut().repos = vec![repo.to_string()];
        self.menus_again();
        self.changed();
    }

    pub fn only_author(&self, author: &str) {
        self.state.view.borrow_mut().authors = vec![author.to_string()];
        self.menus_again();
        self.changed();
    }

    fn menus_again(&self) {
        for menu in [&self.repos, &self.authors] {
            menu.options.replace(Vec::new());
        }
        let (repos, authors) = (self.state.repos.borrow().clone(), self.state.authors.borrow().clone());
        self.offer_menus(&repos, &authors);
    }

    /// The values the menus list, from the pull requests that can be shown. A value that was picked and is gone stays picked, and
    /// shows in the count, until Clear.
    pub fn offer(&self, prs: &[PullRequest]) {
        let mut names: Vec<String> = Vec::new();
        for pr in prs {
            if !names.contains(&pr.repo) {
                names.push(pr.repo.clone());
            }
        }
        let labels = repo_labels(&names);
        let mut repos: Options = names
            .iter()
            .map(|repo| (repo.clone(), labels.get(repo).cloned().unwrap_or_else(|| repo.clone())))
            .collect();
        repos.sort_by_key(|(_, label)| label.to_lowercase());
        let mut authors: Vec<String> = prs.iter().map(|pr| pr.author.clone()).collect();
        authors.sort_by_key(|author| author.to_lowercase());
        authors.dedup();
        let authors: Options = authors.into_iter().map(|author| (author.clone(), author)).collect();
        self.state.repos.replace(repos.clone());
        self.state.authors.replace(authors.clone());
        self.offer_menus(&repos, &authors);
    }

    fn offer_menus(&self, repos: &Options, authors: &Options) {
        let view = self.view();
        let (state, this) = (self.state.clone(), self.clone());
        let toggled = |apply: fn(&mut PrView, &str, bool)| {
            let (state, this) = (state.clone(), this.clone());
            move |key: &str, on: bool| {
                apply(&mut state.view.borrow_mut(), key, on);
                this.changed();
            }
        };
        self.repos.offer(repos, &view.repos, toggled(|view, key, on| flip(&mut view.repos, key.to_string(), on)));
        self.authors.offer(
            authors,
            &view.authors,
            toggled(|view, key, on| flip(&mut view.authors, key.to_string(), on)),
        );
        let states: Options =
            PrState::ALL.iter().map(|state| (state.key().to_string(), state_word(state.text()))).collect();
        let picked: Vec<String> = view.states.iter().map(|state| state.key().to_string()).collect();
        self.states.offer(
            &states,
            &picked,
            toggled(|view, key, on| {
                if let Some(state) = PrState::from_key(key) {
                    flip(&mut view.states, state, on);
                }
            }),
        );
        let checks: Options =
            ChecksState::ALL.iter().map(|state| (state.as_str().to_string(), tr(checks_words(*state)))).collect();
        let picked: Vec<String> = view.checks.iter().map(|state| state.as_str().to_string()).collect();
        self.checks.offer(
            &checks,
            &picked,
            toggled(|view, key, on| {
                if let Some(state) = ChecksState::from_key(key) {
                    flip(&mut view.checks, state, on);
                }
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_added_once_and_taken_away_when_switched_off() {
        let mut list = vec!["a".to_string()];
        flip(&mut list, "b".to_string(), true);
        flip(&mut list, "b".to_string(), true);
        assert_eq!(list, ["a", "b"]);
        flip(&mut list, "a".to_string(), false);
        assert_eq!(list, ["b"]);
        flip(&mut list, "zzz".to_string(), false);
        assert_eq!(list, ["b"]);
    }

    #[test]
    fn the_checks_have_a_word_each() {
        let words: Vec<_> = ChecksState::ALL.iter().map(|state| tr(checks_words(*state))).collect();
        assert_eq!(words, ["Passing", "Failing", "Running", "No checks"]);
    }
}
