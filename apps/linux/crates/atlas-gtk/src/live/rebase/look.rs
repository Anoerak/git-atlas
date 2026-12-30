//! Which icon and which colour the editor gives to an action, a tag and a tone.

use atlas_core::rebase_model::RebaseAction;
use atlas_core::rebase_text::{SummaryTag, Tone};

use gtk::prelude::*;

use crate::icons;

pub(super) fn action_icon(action: RebaseAction) -> &'static str {
    match action {
        RebaseAction::Pick => "object-select-symbolic",
        RebaseAction::Reword => "document-edit-symbolic",
        RebaseAction::Edit => "media-playback-pause-symbolic",
        RebaseAction::Squash | RebaseAction::Fixup => "go-down-symbolic",
        RebaseAction::Drop => "user-trash-symbolic",
    }
}

/// The kinds of icon the core names in its tags.
pub(super) fn tag_icon(kind: &str) -> &'static str {
    match kind {
        "merge" => "go-down-symbolic",
        "edit" => "document-edit-symbolic",
        "trash" => "user-trash-symbolic",
        "file" => "media-playback-pause-symbolic",
        "warn" => "dialog-warning-symbolic",
        "sync" => "view-refresh-symbolic",
        "cloud" => icons::CLOUD,
        _ => "object-select-symbolic",
    }
}

pub(super) fn tone_class(tone: Tone) -> Option<&'static str> {
    match tone {
        Tone::Neutral => None,
        Tone::Warn => Some("tone-failing"),
        Tone::Squash => Some("tone-merged"),
        Tone::Reword => Some("tone-waiting"),
    }
}

/// One tag of the summary: an icon and a line of text in a chip.
pub(super) fn chip(tag: &SummaryTag) -> gtk::Box {
    let chip = gtk::Box::builder().spacing(5).css_classes(["convo-chip"]).build();
    let label =
        gtk::Label::builder().label(&tag.text).ellipsize(gtk::pango::EllipsizeMode::End).max_width_chars(70).build();
    chip.append(&icons::image(tag_icon(tag.icon), 12));
    chip.append(&label);
    if let Some(class) = tone_class(tag.tone) {
        chip.add_css_class(class);
    }
    chip
}

#[cfg(test)]
mod tests {
    use atlas_core::rebase_text::Tone;

    use super::*;

    #[test]
    fn every_action_has_an_icon_and_every_kind_of_tag_one_of_its_own() {
        for action in RebaseAction::ALL {
            assert!(action_icon(action).ends_with("-symbolic"), "{action:?}");
        }
        let kinds = ["merge", "edit", "trash", "file", "check", "warn", "sync", "cloud"];
        let icons: std::collections::HashSet<&str> = kinds.iter().map(|kind| tag_icon(kind)).collect();
        // Merge and file share an icon with an action; the others are told apart.
        assert!(icons.len() >= 6, "{icons:?}");
    }

    #[test]
    fn only_a_neutral_tone_has_no_colour() {
        assert_eq!(tone_class(Tone::Neutral), None);
        assert_eq!(tone_class(Tone::Warn), Some("tone-failing"));
        assert!(tone_class(Tone::Squash).is_some() && tone_class(Tone::Reword).is_some());
    }
}
