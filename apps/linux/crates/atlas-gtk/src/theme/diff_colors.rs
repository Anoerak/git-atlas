//! The added and removed colours a person picks in Settings, one pair for each appearance as on the macOS app. For the appearance the
//! window is in they recolour the line, its number column and its sign; with nothing picked there is no rule, and the theme's own
//! green and red stay.

use std::cell::Cell;

use super::palette::Rgb;
use super::tones;

// DiffColors.swift: what a diff starts from on macOS, and here when no Omarchy theme is in use.
pub const ADDED_LIGHT: &str = "#2da44e";
pub const REMOVED_LIGHT: &str = "#d1242f";
pub const ADDED_DARK: &str = "#3fb950";
pub const REMOVED_DARK: &str = "#f85149";

thread_local! {
    // The theme's green and red, and whether the theme is dark: what a diff shows now when nothing is picked.
    static THEME: Cell<Option<(bool, Rgb, Rgb)>> = const { Cell::new(None) };
}

pub fn set_theme_base(dark: bool, added: Rgb, removed: Rgb) {
    THEME.with(|theme| theme.set(Some((dark, added, removed))));
}

/// No theme: a diff starts from the macOS app's colours again.
pub fn clear_theme_base() {
    THEME.with(|theme| theme.set(None));
}

/// The added and removed colours of an appearance when nothing is picked: the Omarchy theme's, when the theme is in that appearance,
/// and else the macOS app's.
pub fn base(dark: bool) -> (String, String) {
    match THEME.with(Cell::get) {
        Some((theme_dark, added, removed)) if theme_dark == dark => (added.hex(), removed.hex()),
        _ if dark => (ADDED_DARK.into(), REMOVED_DARK.into()),
        _ => (ADDED_LIGHT.into(), REMOVED_LIGHT.into()),
    }
}

/// `#rrggbb` in lower case, whatever the case it came in, or an empty text for anything that is not a colour.
pub fn normalize(text: &str) -> String {
    Rgb::parse(text.trim()).map(Rgb::hex).unwrap_or_default()
}

fn rgba(color: Rgb, alpha: f32) -> String {
    format!("rgba({}, {}, {}, {alpha})", color.0, color.1, color.2)
}

// The three rules of one kind of line. `scope` is empty for the diff itself and a parent selector for a sample.
fn rules(scope: &str, class: &str, dark: bool, color: Rgb) -> String {
    let (line, number) = tones::strengths(dark);
    format!(
        "{scope}.{class} {{ background: {}; }}\n{scope}.{class} .diff-number {{ background: {}; }}\n{scope}.{class} .diff-sign {{ color: {}; }}\n",
        rgba(color, line),
        rgba(color, number),
        color.hex()
    )
}

/// The rules for the appearance the window is in; empty when neither colour is picked.
pub fn stylesheet(dark: bool, added: &str, removed: &str) -> String {
    let mut css = String::new();
    if let Some(color) = Rgb::parse(added) {
        css += &rules("", "diff-added", dark, color);
    }
    if let Some(color) = Rgb::parse(removed) {
        css += &rules("", "diff-removed", dark, color);
    }
    css
}

/// The rules for the two samples in Settings, each in its own appearance. The colours are the ones that appearance shows.
pub fn sample_stylesheet(light: (&str, &str), dark: (&str, &str)) -> String {
    let mut css = String::new();
    for (scope, is_dark, (added, removed)) in [(".sample-light ", false, light), (".sample-dark ", true, dark)] {
        if let Some(color) = Rgb::parse(added) {
            css += &rules(scope, "diff-added", is_dark, color);
        }
        if let Some(color) = Rgb::parse(removed) {
            css += &rules(scope, "diff-removed", is_dark, color);
        }
    }
    css
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_kept_as_six_lower_case_digits_and_anything_else_is_none() {
        assert_eq!(normalize("#2DA44E"), "#2da44e");
        assert_eq!(normalize("  #d1242f "), "#d1242f");
        for bad in ["", "red", "2da44e", "#2da44", "#2da44e0", "#gg0000", "rgb(1, 2, 3)"] {
            assert_eq!(normalize(bad), "", "{bad}");
        }
    }

    #[test]
    fn a_dark_window_gets_the_dark_strengths_for_the_line_number_and_sign() {
        let css = stylesheet(true, "#00ff00", "");
        assert!(css.contains(".diff-added { background: rgba(0, 255, 0, 0.2); }"), "{css}");
        assert!(css.contains(".diff-added .diff-number { background: rgba(0, 255, 0, 0.4); }"));
        assert!(css.contains(".diff-added .diff-sign { color: #00ff00; }"));
        assert!(!css.contains("diff-removed"), "only what is picked is written");
    }

    #[test]
    fn a_light_window_gets_the_light_strengths() {
        let css = stylesheet(false, "", "#ff0000");
        assert!(css.contains(".diff-removed { background: rgba(255, 0, 0, 0.22); }"), "{css}");
        assert!(css.contains(".diff-removed .diff-number { background: rgba(255, 0, 0, 0.42); }"));
        assert!(!css.contains("diff-added"));
    }

    #[test]
    fn nothing_picked_or_a_text_that_is_not_a_colour_writes_no_rule() {
        assert_eq!(stylesheet(true, "", ""), "");
        assert_eq!(stylesheet(false, "green", "#12"), "");
    }

    #[test]
    fn the_samples_are_scoped_each_to_its_own_appearance() {
        let css = sample_stylesheet(("#2da44e", "#d1242f"), ("#3fb950", "#f85149"));
        assert!(css.contains(".sample-light .diff-added { background: rgba(45, 164, 78, 0.22); }"), "{css}");
        assert!(css.contains(".sample-dark .diff-removed .diff-number { background: rgba(248, 81, 73, 0.4); }"));
        assert!(css.contains(".sample-dark .diff-added .diff-sign { color: #3fb950; }"));
    }

    #[test]
    fn with_no_theme_the_base_is_the_macos_pair_and_a_theme_gives_its_own_for_its_appearance_only() {
        assert_eq!(base(false), (ADDED_LIGHT.to_string(), REMOVED_LIGHT.to_string()));
        assert_eq!(base(true), (ADDED_DARK.to_string(), REMOVED_DARK.to_string()));
        set_theme_base(true, Rgb(1, 2, 3), Rgb(4, 5, 6));
        assert_eq!(base(true), ("#010203".to_string(), "#040506".to_string()));
        assert_eq!(
            base(false),
            (ADDED_LIGHT.to_string(), REMOVED_LIGHT.to_string()),
            "the theme says nothing about the other appearance"
        );
    }
}
