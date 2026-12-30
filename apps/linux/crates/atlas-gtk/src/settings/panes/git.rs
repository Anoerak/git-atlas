//! The Git pane: the diff first, as on macOS, then the graph and the Changes page. The graph rows are also in the View options menu of its
//! header; both change the same settings.

use adw::prelude::*;

use super::diff;
use crate::i18n::{n_, tr, tr_f};
use crate::settings::rows::{Persist, choice, switch};
use crate::settings::{FileView, HOVER_DELAY_MAX, HOVER_DELAY_MIN, PAGE_MAX, PAGE_MIN, RUN_MAX, RUN_MIN, Settings};

fn graph_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Graph")).build();
    group.add(&switch(
        n_("Remote branches"),
        "",
        settings.remotes(),
        {
            let s = settings.clone();
            move |on| s.set_remotes(on)
        },
        persist,
    ));
    group.add(&switch(
        n_("Tags"),
        "",
        settings.tags(),
        {
            let s = settings.clone();
            move |on| s.set_tags(on)
        },
        persist,
    ));
    group.add(&switch(
        n_("Stashes"),
        "",
        settings.stashes(),
        {
            let s = settings.clone();
            move |on| s.set_stashes(on)
        },
        persist,
    ));
    group.add(&switch(
        n_("First-parent only"),
        n_("Hides commits that were merged in from other branches"),
        settings.first_parent(),
        {
            let s = settings.clone();
            move |on| s.set_first_parent(on)
        },
        persist,
    ));
    group.add(&switch(
        n_("Collapse plain commits"),
        n_("Folds runs with no branch, tag or merge into one line"),
        settings.collapse_runs(),
        {
            let s = settings.clone();
            move |on| s.set_collapse_runs(on)
        },
        persist,
    ));
    let run = adw::SpinRow::with_range(f64::from(RUN_MIN), f64::from(RUN_MAX), 1.0);
    run.set_title(&tr("Fold runs of"));
    run.set_subtitle(&tr("This many plain commits in a row, or more"));
    run.set_value(f64::from(settings.run_length()));
    run.set_sensitive(settings.collapse_runs());
    run.connect_value_notify({
        let (settings, persist) = (settings.clone(), persist.clone());
        move |row| {
            settings.set_run_length(row.value() as u32);
            persist();
        }
    });
    settings.bind_property("collapse-runs", &run, "sensitive").sync_create().build();
    group.add(&run);
    group.add(&switch(
        n_("Date headings"),
        n_("Today, Yesterday, Last 7 days, then by month"),
        settings.date_headings(),
        {
            let s = settings.clone();
            move |on| s.set_date_headings(on)
        },
        persist,
    ));
    let page = adw::SpinRow::with_range(f64::from(PAGE_MIN), f64::from(PAGE_MAX), 50.0);
    page.set_title(&tr("Commits per page"));
    page.set_subtitle(&tr_f!(
        "{min} to {max}. The first read, and each press of Show more commits.",
        min = PAGE_MIN,
        max = PAGE_MAX
    ));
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

fn hover_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Hover cards")).build();
    group.add(&switch(
        n_("Show details when the pointer rests on a commit or a branch"),
        n_("A card with who and when, the files, and the branches and tags that reach a commit, or where a branch stands."),
        settings.hover_cards(),
        { let s = settings.clone(); move |on| s.set_hover_cards(on) },
        persist,
    ));
    let delay = adw::SpinRow::with_range(f64::from(HOVER_DELAY_MIN), f64::from(HOVER_DELAY_MAX), 100.0);
    delay.set_title(&tr("Card delay"));
    delay.set_subtitle(&tr("Milliseconds the pointer waits before the card rises"));
    delay.set_value(f64::from(settings.hover_delay()));
    delay.connect_value_notify({
        let (settings, persist) = (settings.clone(), persist.clone());
        move |row| {
            settings.set_hover_delay(row.value() as u32);
            persist();
        }
    });
    settings.bind_property("hover-cards", &delay, "sensitive").sync_create().build();
    group.add(&delay);
    group
}

fn changes_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Changes")).build();
    group.add(&choice(
        n_("Changed files"),
        n_("In Changes. A tree folds its folders."),
        &[n_("List"), n_("Tree")],
        settings.file_view() as u32,
        {
            let s = settings.clone();
            move |index| s.set_file_view(if index == 0 { FileView::List } else { FileView::Tree })
        },
        persist,
    ));
    group
}

fn branches_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Sidebar")).build();
    group.add(&switch(
        n_("Flat branch list"),
        n_("One list with the whole name of each branch, remote branch and tag, instead of folders at each slash."),
        settings.flat_branches(),
        {
            let s = settings.clone();
            move |on| s.set_flat_branches(on)
        },
        persist,
    ));
    group
}

fn sync_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Pull and push")).build();
    group.add(&switch(
        n_("Allow force push (with lease)"),
        n_("After a rebase or a reset, publishing the branch needs a force push. It refuses if somebody else pushed since your last fetch."),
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
    page.add(&hover_group(settings, persist));
    page.add(&changes_group(settings, persist));
    page.add(&branches_group(settings, persist));
    page.add(&sync_group(settings, persist));
    page.add(&super::assistant::group(settings, persist));
    page
}
