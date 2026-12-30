//! The fills that differ between a light and a dark window, with the strengths of Theme.swift: white at an opacity on a dark window,
//! black on a light one. They are written for the scheme the window is in, and again when it changes.

struct Tones {
    hover: &'static str,
    chip: &'static str,
    chip_soft: &'static str,
    field: &'static str,
    // How strong an added or removed line is, and its number column.
    line: f32,
    number: f32,
}

const DARK: Tones = Tones {
    hover: "rgba(255, 255, 255, 0.05)",
    chip: "rgba(255, 255, 255, 0.12)",
    chip_soft: "rgba(255, 255, 255, 0.08)",
    field: "rgba(0, 0, 0, 0.28)",
    line: 0.2,
    number: 0.4,
};

const LIGHT: Tones = Tones {
    hover: "rgba(0, 0, 0, 0.04)",
    chip: "rgba(0, 0, 0, 0.07)",
    chip_soft: "rgba(0, 0, 0, 0.05)",
    field: "rgba(0, 0, 0, 0.05)",
    line: 0.22,
    number: 0.42,
};

/// How strong an added or removed line is, and its number column, in a dark or a light window.
pub(super) fn strengths(dark: bool) -> (f32, f32) {
    let t = if dark { DARK } else { LIGHT };
    (t.line, t.number)
}

pub fn stylesheet(dark: bool) -> String {
    let t = if dark { DARK } else { LIGHT };
    let Tones { hover, chip, chip_soft, field, line, number } = t;
    // A hovered row that is also selected keeps the selected fill.
    format!(
        ".pull-list > row.activatable:hover:not(:selected), .graph-list > row:hover:not(:selected), .changes-list > row:hover:not(:selected) {{ background: {hover}; }}\n\
         .changes-badge, .origin-chip {{ background: {chip}; }}\n\
         .diff-empty {{ background: {chip_soft}; }}\n\
         .commit-message {{ background: {field}; }}\n\
         .diff-added {{ background: alpha(var(--success-bg-color), {line}); }}\n\
         .diff-added .diff-number {{ background: alpha(var(--success-bg-color), {number}); }}\n\
         .diff-removed {{ background: alpha(var(--destructive-bg-color), {line}); }}\n\
         .diff-removed .diff-number {{ background: alpha(var(--destructive-bg-color), {number}); }}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dark_window_gets_white_fills_and_the_dark_strengths() {
        let css = stylesheet(true);
        assert!(css.contains("row:hover:not(:selected) { background: rgba(255, 255, 255, 0.05); }"), "{css}");
        assert!(css.contains(".changes-badge, .origin-chip { background: rgba(255, 255, 255, 0.12); }"));
        assert!(css.contains(".commit-message { background: rgba(0, 0, 0, 0.28); }"));
        assert!(css.contains(".diff-added { background: alpha(var(--success-bg-color), 0.2); }"));
        assert!(css.contains(".diff-removed .diff-number { background: alpha(var(--destructive-bg-color), 0.4); }"));
    }

    #[test]
    fn a_light_window_gets_black_fills_and_the_light_strengths() {
        let css = stylesheet(false);
        assert!(css.contains("{ background: rgba(0, 0, 0, 0.04); }"), "{css}");
        assert!(css.contains(".changes-badge, .origin-chip { background: rgba(0, 0, 0, 0.07); }"));
        assert!(css.contains(".diff-empty { background: rgba(0, 0, 0, 0.05); }"));
        assert!(css.contains(".diff-added { background: alpha(var(--success-bg-color), 0.22); }"));
        assert!(css.contains(".diff-removed .diff-number { background: alpha(var(--destructive-bg-color), 0.42); }"));
    }
}
