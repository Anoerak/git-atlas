//! Marks a text that the window translates where it shows it, `tr(entry)`: the extraction of `tools/i18n.sh` finds what `n_` wraps.

pub const fn n_(msgid: &'static str) -> &'static str {
    msgid
}
