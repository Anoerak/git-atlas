//! The Git pane: the diff first, as on macOS, then the graph and the Changes page. Their rows are here because the graph has no toolbar of
//! its own yet.

use adw::prelude::*;

use super::diff;
use crate::settings::rows::{Persist, choice, switch};
use crate::settings::{FileView, PAGE_MAX, PAGE_MIN, Settings};

fn graph_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Graph").build();
    group.add(&switch("Remote branches", "", settings.remotes(), { let s = settings.clone(); move |on| s.set_remotes(on) }, persist));
    group.add(&switch("Tags", "", settings.tags(), { let s = settings.clone(); move |on| s.set_tags(on) }, persist));
    group.add(&switch("Stashes", "", settings.stashes(), { let s = settings.clone(); move |on| s.set_stashes(on) }, persist));
    group.add(&switch(
        "First-parent only",
        "Hides commits that were merged in from other branches",
        settings.first_parent(),
        { let s = settings.clone(); move |on| s.set_first_parent(on) },
        persist,
    ));
    let page = adw::SpinRow::with_range(f64::from(PAGE_MIN), f64::from(PAGE_MAX), 50.0);
    page.set_title("Commits per page");
    page.set_subtitle(&format!("{PAGE_MIN} to {PAGE_MAX}. The first read, and each press of Show more commits."));
    page.set_value(f64::from(settings.page_size()));
    page.connect_value_notify({
        let (settings, persist) = (settings.clone(), persist.clone());
        move |row| {
            settings.set_page_size(row.value() as u32);
            persist();
        }
    });
    group.add(&page);
    group
}

fn changes_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Changes").build();
    group.add(&choice(
        "Changed files",
        "In Changes. A tree folds its folders.",
        &["List", "Tree"],
        settings.file_view() as u32,
        { let s = settings.clone(); move |index| s.set_file_view(if index == 0 { FileView::List } else { FileView::Tree }) },
        persist,
    ));
    group
}

fn sync_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Pull and push").build();
    group.add(&switch(
        "Allow force push (with lease)",
        "After a rebase or a reset, publishing the branch needs a force push. It refuses if somebody else pushed since your last fetch.",
        settings.allow_force_push(),
        { let s = settings.clone(); move |on| s.set_allow_force_push(on) },
        persist,
    ));
    group
}

pub fn page(dialog: &adw::Dialog, settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.add(&diff::group(dialog, settings, persist));
    page.add(&graph_group(settings, persist));
    page.add(&changes_group(settings, persist));
    page.add(&sync_group(settings, persist));
    page
}
