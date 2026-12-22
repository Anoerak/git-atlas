use adw::prelude::*;
use atlas_core::{RefRecord, RefsData};
use gtk::glib;

fn subtitle(record: &RefRecord) -> String {
    let mut parts = Vec::new();
    if let Some(upstream) = &record.upstream {
        parts.push(upstream.clone());
    }
    if record.ahead > 0 {
        parts.push(format!("{} ahead", record.ahead));
    }
    if record.behind > 0 {
        parts.push(format!("{} behind", record.behind));
    }
    if record.merged {
        parts.push("merged".to_string());
    }
    parts.push(record.hash.chars().take(7).collect());
    parts.join(" \u{b7} ")
}

// Row titles and subtitles are Pango markup, so a branch named "a&b" must be escaped.
fn row(record: &RefRecord) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(glib::markup_escape_text(&record.name))
        .subtitle(glib::markup_escape_text(&subtitle(record)))
        .build();
    if record.current {
        row.add_prefix(&gtk::Image::from_icon_name("object-select-symbolic"));
    }
    row
}

fn group(title: &str, records: &[RefRecord]) -> Option<adw::PreferencesGroup> {
    if records.is_empty() {
        return None;
    }
    let group = adw::PreferencesGroup::builder().title(title).build();
    for record in records {
        group.add(&row(record));
    }
    Some(group)
}

pub fn refs_page(data: &RefsData) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    for (title, records) in [("Branches", &data.branches), ("Remotes", &data.remotes), ("Tags", &data.tags)] {
        if let Some(group) = group(title, records) {
            page.add(&group);
        }
    }
    page
}
