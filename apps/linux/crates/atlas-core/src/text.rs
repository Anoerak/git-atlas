//! Texts the core crates hand to the user. `n_` marks a text in a table that the window translates where it shows it, `tr(entry)`; `tl`,
//! `tl_n` and the macros `tlf!` and `tlnf!` look a text up at once, through the lookups the window gives to `set_lookup`. The extraction
//! of `tools/i18n.sh` finds what each of them wraps.

use std::sync::OnceLock;

pub const fn n_(msgid: &'static str) -> &'static str {
    msgid
}

type Lookup = fn(&str) -> String;
type LookupPlural = fn(&str, &str, u64) -> String;

static LOOKUP: OnceLock<(Lookup, LookupPlural)> = OnceLock::new();

/// The window gives the lookups of its catalogs once, when it starts. Without them (in a test, in a tool) a text stays English.
pub fn set_lookup(one: Lookup, plural: LookupPlural) {
    let _ = LOOKUP.set((one, plural));
}

/// A text the core builds for the user, in the language of the system once the window has given its lookups.
pub fn tl(msgid: &str) -> String {
    LOOKUP.get().map_or_else(|| msgid.to_string(), |(one, _)| one(msgid))
}

/// The form of a text that goes with `n`.
pub fn tl_n(singular: &str, plural: &str, n: u64) -> String {
    LOOKUP
        .get()
        .map_or_else(|| if n == 1 { singular } else { plural }.to_string(), |(_, many)| many(singular, plural, n))
}

/// Puts the values where `{name}` stands in a text. Other braces stay as they are. A translation may move a name, never drop or invent one
/// (`msgfmt --check-format` refuses that).
pub fn fill(text: String, values: &[(&str, String)]) -> String {
    if values.is_empty() || !text.contains('{') {
        return text;
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text.as_str();
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after
            .find('}')
            .and_then(|end| values.iter().find(|(name, _)| *name == &after[..end]).map(|(_, value)| (end, value)))
        {
            Some((end, value)) => {
                out.push_str(value);
                rest = &after[end + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A text with named values, as `tr_f!` in the window: `tlf!("Merge {branch} into {base}", branch = a, base = b)`.
#[macro_export]
macro_rules! tlf {
    ($msgid:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::text::fill($crate::text::tl($msgid), &[$((stringify!($name), $value.to_string())),*])
    };
}

/// A text that counts, as `tr_nf!` in the window: `{count}` is `n`.
#[macro_export]
macro_rules! tlnf {
    ($one:literal, $other:literal, $n:expr $(, $name:ident = $value:expr)* $(,)?) => {{
        let n = $n as u64;
        $crate::text::fill($crate::text::tl_n($one, $other, n), &[("count", n.to_string()) $(, (stringify!($name), $value.to_string()))*])
    }};
}
