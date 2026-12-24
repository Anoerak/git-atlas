//! Which live activities the shell widget shows: the names of the kinds, comma separated, in the order of the list.

use atlas_github::activity::{ALL_KINDS, Kind};

/// Only the names of known kinds, once each, in the order of the list; anything else in the text is dropped.
pub fn normalize(text: &str) -> String {
    let wanted: Vec<&str> = text.split(',').map(str::trim).collect();
    ALL_KINDS.into_iter().filter(|kind| wanted.contains(&kind.as_str())).map(Kind::as_str).collect::<Vec<_>>().join(",")
}

/// A file written before a kind existed: when it had every kind there was, the new one is on too, as it is for a new user. A list the
/// user cut by hand stays as it is.
pub fn upgrade(text: &str) -> String {
    let known: Vec<Kind> = parse(text);
    let before: Vec<Kind> = ALL_KINDS.into_iter().filter(|kind| !NEWER.contains(kind)).collect();
    if known.len() == before.len() && before.iter().all(|kind| known.contains(kind)) { all() } else { normalize(text) }
}

/// The kinds that came after the first list of five, in the order they came.
const NEWER: [Kind; 1] = [Kind::Sync];

pub fn all() -> String {
    ALL_KINDS.map(Kind::as_str).join(",")
}

pub fn parse(text: &str) -> Vec<Kind> {
    text.split(',').filter_map(|name| Kind::from_name(name.trim())).collect()
}

pub fn has(text: &str, kind: Kind) -> bool {
    parse(text).contains(&kind)
}

pub fn with(text: &str, kind: Kind, on: bool) -> String {
    let mut kinds = parse(text);
    kinds.retain(|known| *known != kind);
    if on {
        kinds.push(kind);
    }
    normalize(&kinds.iter().map(|kind| kind.as_str()).collect::<Vec<_>>().join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_names_stay_once_in_the_order_of_the_list() {
        assert_eq!(normalize("merged, push,bogus,push,operation"), "operation,push,merged");
        assert_eq!(normalize("sync, checks"), "sync,checks");
        assert_eq!(normalize(""), "");
        assert_eq!(normalize(&all()), all());
    }

    #[test]
    fn a_list_with_every_older_kind_gets_the_newer_ones_and_a_cut_list_does_not() {
        assert_eq!(upgrade("operation,push,checks,merged,reviewRequested"), all());
        assert_eq!(upgrade("operation, push , checks,merged,reviewRequested,bogus"), all());
        assert_eq!(upgrade("operation,push,checks,merged"), "operation,push,checks,merged");
        assert_eq!(upgrade(""), "", "everything switched off stays off");
        assert_eq!(upgrade(&all()), all());
    }

    #[test]
    fn a_kind_is_turned_on_and_off_without_touching_the_others() {
        let text = with(&all(), Kind::Push, false);
        assert_eq!(text, "operation,sync,checks,merged,reviewRequested");
        assert!(!has(&text, Kind::Push) && has(&text, Kind::Checks));
        assert_eq!(with(&text, Kind::Push, true), all());
        assert_eq!(with("", Kind::Merged, true), "merged");
    }
}
