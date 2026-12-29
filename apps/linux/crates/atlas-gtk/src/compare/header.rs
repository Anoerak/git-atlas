//! The top of the Compare page: the two refs with the swap between them, the three ways to list the files, the tree or the list of them,
//! and the line about what a merge would do.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::compare_model::{CompareMode, MergeBanner};
use gtk::prelude::*;

use crate::i18n::{n_, tr};
use crate::settings::FileView;

/// What the person picked. A side with no ref is None.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub base: Option<String>,
    pub target: Option<String>,
    pub mode: CompareMode,
}

type Changed = Rc<RefCell<Option<Box<dyn Fn(Choice)>>>>;

/// A drop-down of ref names with a search, which can also hold a name that is not among them, such as the hash of a commit. A drop-down
/// always has something selected, so the first entry stands for no ref.
struct Picker {
    widget: gtk::DropDown,
    names: gtk::StringList,
}

const NONE: &str = n_("Choose a ref");

impl Picker {
    fn new(title: &str) -> Self {
        let names = gtk::StringList::new(&[&tr(NONE)]);
        let widget =
            gtk::DropDown::builder().model(&names).enable_search(true).hexpand(true).tooltip_text(tr(title)).build();
        widget.set_expression(Some(gtk::PropertyExpression::new(
            gtk::StringObject::static_type(),
            None::<gtk::Expression>,
            "string",
        )));
        Self { widget, names }
    }

    fn selected(&self) -> Option<String> {
        match self.widget.selected() {
            0 | gtk::INVALID_LIST_POSITION => None,
            at => self.names.string(at).map(|name| name.to_string()),
        }
    }

    fn listed(&self) -> Vec<String> {
        (1..self.names.n_items()).filter_map(|at| self.names.string(at)).map(|name| name.to_string()).collect()
    }

    /// Selects `name`, adding it when it is not listed.
    fn select(&self, name: Option<&str>) {
        let Some(name) = name else { return self.widget.set_selected(0) };
        let at = (1..self.names.n_items())
            .find(|at| self.names.string(*at).is_some_and(|known| known == name))
            .unwrap_or_else(|| {
                self.names.append(name);
                self.names.n_items() - 1
            });
        self.widget.set_selected(at);
    }

    /// Replaces the names, keeping the choice. Nothing changes when the names are the same, so that a read of the repository that
    /// moved no ref does not disturb the person choosing.
    fn set_names(&self, names: &[String]) {
        let keep = self.selected();
        let mut all = names.to_vec();
        if let Some(kept) = keep.as_ref().filter(|kept| !all.contains(kept)) {
            all.push(kept.clone());
        }
        if self.listed() == all {
            return;
        }
        let refs: Vec<&str> = all.iter().map(String::as_str).collect();
        self.names.splice(1, self.names.n_items() - 1, &refs);
        self.select(keep.as_deref());
    }
}

pub struct Header {
    widget: gtk::Box,
    base: Picker,
    target: Picker,
    swap: gtk::Button,
    modes: Vec<(CompareMode, gtk::ToggleButton)>,
    spinner: gtk::Spinner,
    tree: gtk::ToggleButton,
    list: gtk::ToggleButton,
    banner: gtk::Box,
    banner_icon: gtk::Image,
    banner_title: gtk::Label,
    banner_text: gtk::Label,
    banner_files: gtk::Label,
    // True while the page sets the pickers itself, so that this is not taken for the person choosing.
    quiet: Cell<bool>,
    changed: Changed,
}

fn label(text: &str) -> gtk::Label {
    let text = &tr(text);
    gtk::Label::builder().label(text).css_classes(["dim-label"]).build()
}

impl Header {
    pub fn new(view: FileView, on_view: impl Fn(FileView) + 'static) -> Rc<Self> {
        let (base, target) = (
            Picker::new(n_("The base: what the other ref is compared with")),
            Picker::new(n_("The ref that is compared with the base")),
        );
        let swap = gtk::Button::builder()
            .icon_name(crate::icons::COMPARE)
            .tooltip_text(tr("Swap the two refs"))
            .css_classes(["flat"])
            .sensitive(false)
            .build();
        let refs = gtk::Box::builder().spacing(8).build();
        for part in [
            label(n_("Base")).upcast::<gtk::Widget>(),
            base.widget.clone().upcast(),
            swap.clone().upcast(),
            label(n_("Compare")).upcast(),
            target.widget.clone().upcast(),
        ] {
            refs.append(&part);
        }
        let modes_box = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
        let mut modes = Vec::new();
        let mut first: Option<gtk::ToggleButton> = None;
        for mode in CompareMode::ALL {
            let button = gtk::ToggleButton::builder()
                .label(tr(mode.label()))
                .tooltip_text(tr(mode.note()))
                .active(mode == CompareMode::Tips)
                .build();
            if let Some(first) = &first {
                button.set_group(Some(first));
            } else {
                first = Some(button.clone());
            }
            modes_box.append(&button);
            modes.push((mode, button));
        }
        let spinner = gtk::Spinner::builder().visible(false).build();
        let tree = gtk::ToggleButton::builder().label(tr("Tree")).active(view == FileView::Tree).build();
        let list = gtk::ToggleButton::builder().label(tr("List")).group(&tree).active(view == FileView::List).build();
        let views = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
        views.append(&tree);
        views.append(&list);
        let options = gtk::Box::builder().spacing(8).build();
        options.append(&modes_box);
        options.append(&gtk::Box::builder().hexpand(true).build());
        options.append(&spinner);
        options.append(&views);

        let banner_icon = gtk::Image::builder().valign(gtk::Align::Start).pixel_size(16).build();
        let banner_title = gtk::Label::builder().xalign(0.0).css_classes(["heading"]).build();
        let banner_text = gtk::Label::builder().xalign(0.0).wrap(true).css_classes(["dim-label"]).build();
        let banner_files = gtk::Label::builder().xalign(0.0).wrap(true).css_classes(["monospace", "error"]).build();
        let lines = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(3).hexpand(true).build();
        for part in [&banner_title, &banner_text, &banner_files] {
            lines.append(part);
        }
        let banner = gtk::Box::builder().spacing(10).visible(false).css_classes(["merge-banner"]).build();
        banner.append(&banner_icon);
        banner.append(&lines);

        let widget = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .margin_start(14)
            .margin_end(14)
            .margin_top(10)
            .margin_bottom(10)
            .build();
        for part in [refs.upcast::<gtk::Widget>(), options.upcast(), banner.clone().upcast()] {
            widget.append(&part);
        }
        let header = Rc::new(Self {
            widget,
            base,
            target,
            swap,
            modes,
            spinner,
            tree,
            list,
            banner,
            banner_icon,
            banner_title,
            banner_text,
            banner_files,
            quiet: Cell::new(false),
            changed: Rc::default(),
        });
        header.wire(on_view);
        header
    }

    fn wire(self: &Rc<Self>, on_view: impl Fn(FileView) + 'static) {
        for picker in [&self.base, &self.target] {
            let header = Rc::downgrade(self);
            picker.widget.connect_selected_notify(move |_| {
                if let Some(header) = header.upgrade() {
                    header.announce();
                }
            });
        }
        for (_, button) in &self.modes {
            let header = Rc::downgrade(self);
            button.connect_toggled(move |button| {
                if let (true, Some(header)) = (button.is_active(), header.upgrade()) {
                    header.announce();
                }
            });
        }
        self.swap.connect_clicked({
            let header = Rc::downgrade(self);
            move |_| {
                if let Some(header) = header.upgrade() {
                    let (base, target) = (header.base.selected(), header.target.selected());
                    header.quiet.set(true);
                    header.base.select(target.as_deref());
                    header.target.select(base.as_deref());
                    header.quiet.set(false);
                    header.announce();
                }
            }
        });
        let on_view = Rc::new(on_view);
        for (button, view) in [(&self.tree, FileView::Tree), (&self.list, FileView::List)] {
            let on_view = on_view.clone();
            button.connect_toggled(move |button| {
                if button.is_active() {
                    on_view(view);
                }
            });
        }
    }

    fn announce(&self) {
        let choice = self.choice();
        self.swap.set_sensitive(choice.base.is_some() && choice.target.is_some());
        if self.quiet.get() {
            return;
        }
        if let Some(f) = self.changed.borrow().as_ref() {
            f(choice);
        }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.widget
    }

    pub fn connect_changed(&self, f: impl Fn(Choice) + 'static) {
        *self.changed.borrow_mut() = Some(Box::new(f));
    }

    pub fn choice(&self) -> Choice {
        let mode =
            self.modes.iter().find(|(_, button)| button.is_active()).map_or(CompareMode::Tips, |(mode, _)| *mode);
        Choice { base: self.base.selected(), target: self.target.selected(), mode }
    }

    /// Sets the choice from outside (a menu, a restored session). It is announced once, as a choice of the person is.
    pub fn set_choice(&self, choice: &Choice) {
        self.quiet.set(true);
        self.base.select(choice.base.as_deref());
        self.target.select(choice.target.as_deref());
        if let Some((_, button)) = self.modes.iter().find(|(mode, _)| *mode == choice.mode) {
            button.set_active(true);
        }
        self.quiet.set(false);
        self.announce();
    }

    pub fn set_names(&self, names: &[String]) {
        self.quiet.set(true);
        self.base.set_names(names);
        self.target.set_names(names);
        self.quiet.set(false);
    }

    /// Shows the way the files are listed, which another window or Settings changed.
    pub fn show_view(&self, view: FileView) {
        match view {
            FileView::Tree => self.tree.set_active(true),
            FileView::List => self.list.set_active(true),
        }
    }

    pub fn set_busy(&self, busy: bool) {
        self.spinner.set_visible(busy);
        self.spinner.set_spinning(busy);
    }

    pub fn focus(&self) -> bool {
        self.base.widget.grab_focus()
    }

    pub fn set_banner(&self, banner: Option<&MergeBanner>, conflicts: &[String]) {
        let Some(banner) = banner else { return self.banner.set_visible(false) };
        self.banner_icon.set_icon_name(Some(if banner.warns {
            "dialog-warning-symbolic"
        } else {
            "emblem-ok-symbolic"
        }));
        self.banner_title.set_label(&banner.title);
        self.banner_text.set_label(&banner.text);
        self.banner_files.set_label(&conflicts.join("\n"));
        self.banner_files.set_visible(!conflicts.is_empty());
        self.banner.set_css_classes(&["merge-banner", if banner.warns { "warns" } else { "clean" }]);
        self.banner.set_visible(true);
    }
}
