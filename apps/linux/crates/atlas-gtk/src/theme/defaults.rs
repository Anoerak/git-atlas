//! The colours of the macOS app, for a window without an Omarchy theme (another desktop, or Omarchy's folder missing): the status
//! colours, the accent and the text of Theme.swift and the added and removed colours of DiffColors.swift. Backgrounds stay
//! libadwaita's, as the macOS app leaves them to the system. A theme's own stylesheet is loaded above this one and wins.

use super::diff_colors;

struct Colors {
    text: &'static str,
    accent: &'static str,
    passing: &'static str,
    failing: &'static str,
    running: &'static str,
    moved: &'static str,
    merged: &'static str,
    added: &'static str,
    removed: &'static str,
}

const DARK: Colors = Colors {
    text: "#cccccc",
    accent: "#0a84ff",
    passing: "#81b88b",
    failing: "#f2777a",
    running: "#e2a53a",
    moved: "#7cb4ff",
    merged: "#a371f7",
    added: diff_colors::ADDED_DARK,
    removed: diff_colors::REMOVED_DARK,
};

const LIGHT: Colors = Colors {
    text: "#24292f",
    accent: "#0a84ff",
    passing: "#1a7f37",
    failing: "#cf222e",
    running: "#9a6700",
    moved: "#0969da",
    merged: "#8250df",
    added: diff_colors::ADDED_LIGHT,
    removed: diff_colors::REMOVED_LIGHT,
};

pub fn stylesheet(dark: bool) -> String {
    let c = if dark { DARK } else { LIGHT };
    let Colors { text, accent, passing, failing, running, moved, merged, added, removed } = c;
    // Text on the accent and on the status fills is white in both schemes, as the macOS buttons and chips draw it.
    format!(
        ":root {{\n  --accent-color: {accent};\n  --accent-bg-color: {accent};\n  --accent-fg-color: #ffffff;\n  \
         --success-color: {passing};\n  --success-bg-color: {added};\n  --success-fg-color: #ffffff;\n  \
         --destructive-color: {failing};\n  --destructive-bg-color: {removed};\n  --destructive-fg-color: #ffffff;\n  \
         --error-color: {failing};\n  --error-bg-color: {removed};\n  --error-fg-color: #ffffff;\n  \
         --warning-color: {running};\n  --warning-bg-color: {running};\n  --warning-fg-color: #ffffff;\n  \
         --atlas-moved-color: {moved};\n  --atlas-merged-color: {merged};\n  --window-fg-color: {text};\n  --view-fg-color: {text};\n}}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_takes_the_dark_values_of_theme_swift() {
        let css = stylesheet(true);
        assert!(css.contains("--accent-bg-color: #0a84ff;"), "{css}");
        assert!(css.contains("--success-color: #81b88b;"));
        assert!(css.contains("--destructive-color: #f2777a;"));
        assert!(css.contains("--warning-color: #e2a53a;"));
        assert!(css.contains("--atlas-moved-color: #7cb4ff;"));
        assert!(css.contains("--atlas-merged-color: #a371f7;"));
        assert!(css.contains("--window-fg-color: #cccccc;"));
        assert!(css.contains("--success-bg-color: #3fb950;"));
        assert!(css.contains("--destructive-bg-color: #f85149;"));
    }

    #[test]
    fn light_takes_the_light_values() {
        let css = stylesheet(false);
        assert!(css.contains("--success-color: #1a7f37;"), "{css}");
        assert!(css.contains("--destructive-color: #cf222e;"));
        assert!(css.contains("--warning-color: #9a6700;"));
        assert!(css.contains("--atlas-moved-color: #0969da;"));
        assert!(css.contains("--atlas-merged-color: #8250df;"));
        assert!(css.contains("--window-fg-color: #24292f;"));
        assert!(css.contains("--success-bg-color: #2da44e;"));
        assert!(css.contains("--destructive-bg-color: #d1242f;"));
    }
}
