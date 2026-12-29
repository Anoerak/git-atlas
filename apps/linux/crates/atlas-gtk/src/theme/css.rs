//! The stylesheet that gives libadwaita the colours of the Omarchy theme. libadwaita draws everything from named colours, exposed
//! as CSS variables, so redefining those recolours every widget, and the ones added later, without a rule per widget.

use super::palette::{Palette, Rgb};

fn rgba(rgb: Rgb, alpha: f32) -> String {
    format!("rgba({}, {}, {}, {alpha})", rgb.0, rgb.1, rgb.2)
}

// Text on a coloured fill: whichever of the theme's two ends reads better.
fn on(fill: Rgb, light: Rgb, dark: Rgb) -> Rgb {
    if fill.contrast(light) >= fill.contrast(dark) { light } else { dark }
}

/// None when the theme lacks a background, a foreground or an accent that is a plain colour: the window then keeps libadwaita's own.
pub fn stylesheet(palette: &Palette) -> Option<String> {
    let background = palette.color("background")?;
    let foreground = palette.color("foreground")?;
    let accent = palette.color("accent")?;
    let color = |key: &str, fallback: Rgb| palette.color(key).unwrap_or(fallback);
    let (light, dark) = if palette.dark { (foreground, background) } else { (background, foreground) };
    let text_on = |fill: Rgb| on(fill, light, dark);

    let side = color("dark_background", background.mix(Rgb::BLACK, 25));
    let card = background.mix(foreground, 7);
    let popover = background.mix(foreground, 10);
    let border = background.mix(foreground, 14);
    let shade = rgba(Rgb::BLACK, if palette.dark { 0.36 } else { 0.07 });
    // The text variant of a status colour is the brighter one on a dark theme, where the plain one is the fill.
    let status = |plain: &str, bright: &str| {
        let fill = color(plain, accent);
        let text = if palette.dark { color(bright, fill) } else { fill };
        (fill, text, text_on(fill))
    };
    let (destructive, destructive_text, destructive_on) = status("red", "bright_red");
    let (success, success_text, success_on) = status("green", "bright_green");
    let (warning, warning_text, warning_on) = status("yellow", "bright_yellow");
    let (_, merged_text, _) = status("magenta", "bright_magenta");

    let mut roles: Vec<(&str, String)> = vec![
        ("accent-color", accent.hex()),
        ("accent-bg-color", accent.hex()),
        ("accent-fg-color", text_on(accent).hex()),
        ("destructive-color", destructive_text.hex()),
        ("destructive-bg-color", destructive.hex()),
        ("destructive-fg-color", destructive_on.hex()),
        ("success-color", success_text.hex()),
        ("success-bg-color", success.hex()),
        ("success-fg-color", success_on.hex()),
        ("atlas-merged-color", merged_text.hex()),
        ("atlas-moved-color", color("blue", accent).hex()),
        ("warning-color", warning_text.hex()),
        ("warning-bg-color", warning.hex()),
        ("warning-fg-color", warning_on.hex()),
        ("error-color", destructive_text.hex()),
        ("error-bg-color", destructive.hex()),
        ("error-fg-color", destructive_on.hex()),
        ("window-bg-color", background.hex()),
        ("window-fg-color", foreground.hex()),
        ("view-bg-color", background.hex()),
        ("view-fg-color", foreground.hex()),
        ("headerbar-bg-color", background.hex()),
        ("headerbar-fg-color", foreground.hex()),
        ("headerbar-border-color", border.hex()),
        ("headerbar-backdrop-color", background.hex()),
        ("headerbar-shade-color", shade.clone()),
        ("headerbar-darker-shade-color", shade.clone()),
        ("sidebar-bg-color", side.hex()),
        ("sidebar-fg-color", foreground.hex()),
        ("sidebar-backdrop-color", side.hex()),
        ("sidebar-border-color", border.hex()),
        ("sidebar-shade-color", shade.clone()),
        ("card-bg-color", card.hex()),
        ("card-fg-color", foreground.hex()),
        ("card-shade-color", shade.clone()),
        ("dialog-bg-color", background.hex()),
        ("dialog-fg-color", foreground.hex()),
        ("popover-bg-color", popover.hex()),
        ("popover-fg-color", foreground.hex()),
        ("popover-shade-color", shade.clone()),
        ("thumbnail-bg-color", card.hex()),
        ("thumbnail-fg-color", foreground.hex()),
        ("shade-color", shade),
        ("scrollbar-outline-color", rgba(Rgb::BLACK, if palette.dark { 0.5 } else { 0.12 })),
    ];
    roles.sort_by_key(|(name, _)| *name);
    let body: String = roles.iter().map(|(name, value)| format!("  --{name}: {value};\n")).collect();
    Some(format!(":root {{\n{body}}}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(text: &str) -> String {
        stylesheet(&Palette::parse(text, false)).unwrap()
    }

    #[test]
    fn the_window_takes_the_theme_background_and_accent() {
        let css =
            sheet("background = \"#0b1220\"\nforeground = \"#e3edf8\"\naccent = \"#54e1d2\"\nred = \"#ff7088\"\n");
        assert!(css.contains("--window-bg-color: #0b1220;"));
        assert!(css.contains("--window-fg-color: #e3edf8;"));
        assert!(css.contains("--accent-bg-color: #54e1d2;"));
        // Renamed and copied files take the theme's blue, and the accent when the theme has none.
        assert!(css.contains("--atlas-moved-color: #54e1d2;"));
        // Dark text on the light teal fill, as on the chooser's Select button.
        assert!(css.contains("--accent-fg-color: #0b1220;"));
        // The destructive text is the bright variant on a dark theme: red mixed 20 percent toward white.
        assert!(css.contains("--destructive-color: #ff8da0;"), "{css}");
    }

    #[test]
    fn a_light_theme_keeps_plain_status_colours_and_light_text_on_dark_fills() {
        let css = sheet(
            "mode = \"light\"\nbackground = \"#fffcf0\"\nforeground = \"#100f0f\"\naccent = \"#205ea6\"\nred = \"#d14d41\"\n",
        );
        assert!(css.contains("--accent-fg-color: #fffcf0;"), "{css}");
        assert!(css.contains("--destructive-color: #d14d41;"));
        assert!(css.contains("--shade-color: rgba(0, 0, 0, 0.07);"));
    }

    #[test]
    fn merged_takes_the_themes_magenta_and_its_bright_variant_on_a_dark_theme() {
        let dark =
            sheet("background = \"#0b1220\"\nforeground = \"#e3edf8\"\naccent = \"#54e1d2\"\nmagenta = \"#c678dd\"\n");
        // Magenta mixed 20 percent toward white.
        assert!(dark.contains("--atlas-merged-color: #d193e4;"), "{dark}");
        let light = stylesheet(&Palette::parse(
            "background = \"#fffcf0\"\nforeground = \"#100f0f\"\naccent = \"#205ea6\"\nmagenta = \"#a02f6f\"\n",
            true,
        ))
        .unwrap();
        assert!(light.contains("--atlas-merged-color: #a02f6f;"), "{light}");
    }

    #[test]
    fn a_theme_without_a_plain_colour_for_the_basics_gives_no_stylesheet() {
        assert!(stylesheet(&Palette::parse("accent = \"#54e1d2\"\n", false)).is_none());
        assert!(
            stylesheet(&Palette::parse(
                "background = \"#000000\"\nforeground = \"#ffffff\"\naccent = \"-45deg red blue\"\n",
                false
            ))
            .is_none()
        );
    }
}
