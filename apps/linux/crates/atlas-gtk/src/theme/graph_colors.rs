//! The colours the graph is drawn with. Widgets that draw them with a snapshot, not with CSS, ask for them at draw time and are
//! asked to draw again when the theme or the light or dark setting changes.

use std::cell::RefCell;

use adw::prelude::*;
use gtk::{gdk, glib};

use super::palette::{Palette, Rgb};

/// The lane palette has six colours: the terminal's blue, magenta, cyan, yellow, red and green, in the order of the macOS window.
pub const LANES: usize = 6;
const LANE_KEYS: [&str; LANES] = ["blue", "magenta", "cyan", "yellow", "red", "green"];
// Lines of a lane that hold no commit yet must stay readable on the background: WCAG's 3 for graphics.
const LEGIBLE: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphColors {
    pub lanes: [Rgb; LANES],
    pub foreground: Rgb,
    pub background: Rgb,
}

// A colour that sits too close to the background is mixed towards the foreground until it can be seen.
fn legible(color: Rgb, background: Rgb, foreground: Rgb) -> Rgb {
    (0..=80)
        .step_by(10)
        .map(|percent| color.mix(foreground, percent))
        .find(|mixed| mixed.contrast(background) >= LEGIBLE)
        .unwrap_or(color)
}

impl GraphColors {
    pub fn from_palette(palette: &Palette) -> Option<Self> {
        let (background, foreground) = (palette.color("background")?, palette.color("foreground")?);
        let mut lanes = [foreground; LANES];
        for (lane, key) in lanes.iter_mut().zip(LANE_KEYS) {
            if let Some(color) = palette.color(key) {
                *lane = legible(color, background, foreground);
            }
        }
        Some(GraphColors { lanes, foreground, background })
    }

    /// Without an Omarchy theme: the macOS window's lane colours, deepened on a light background.
    pub fn fallback(dark: bool) -> Self {
        let hex = |values: [u32; LANES]| values.map(|n| Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8));
        if dark {
            GraphColors {
                lanes: hex([0x4da3ff, 0xc586c0, 0x4ec9b0, 0xe2a53a, 0xf2777a, 0x9ccc65]),
                foreground: Rgb(0xff, 0xff, 0xff),
                background: Rgb(0x22, 0x22, 0x26),
            }
        } else {
            GraphColors {
                lanes: hex([0x0969da, 0x8250df, 0x0e8a77, 0xbc7a00, 0xcf222e, 0x4f9a1d]),
                foreground: Rgb(0, 0, 0),
                background: Rgb(0xfa, 0xfa, 0xfb),
            }
        }
    }
}

pub fn rgba(rgb: Rgb, alpha: f32) -> gdk::RGBA {
    gdk::RGBA::new(f32::from(rgb.0) / 255.0, f32::from(rgb.1) / 255.0, f32::from(rgb.2) / 255.0, alpha)
}

thread_local! {
    static THEME: RefCell<Option<GraphColors>> = const { RefCell::new(None) };
    static WIDGETS: RefCell<Vec<glib::WeakRef<gtk::Widget>>> = const { RefCell::new(Vec::new()) };
    static BADGES: RefCell<Option<gtk::CssProvider>> = const { RefCell::new(None) };
}

/// The badge of a local branch takes the colour of its lane, which only the lane palette knows.
pub fn badge_css(colors: &GraphColors) -> String {
    colors
        .lanes
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let (r, g, b) = (c.0, c.1, c.2);
            format!(".badge.lane-{i} {{ color: {}; background: rgba({r}, {g}, {b}, 0.12); border-color: rgba({r}, {g}, {b}, 0.4); }}\n", c.hex())
        })
        .collect()
}

fn refresh_badges() {
    let Some(display) = gtk::gdk::Display::default() else { return };
    BADGES.with(|slot| {
        let mut slot = slot.borrow_mut();
        let provider = slot.get_or_insert_with(|| {
            let provider = gtk::CssProvider::new();
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
            );
            provider
        });
        provider.load_from_string(&badge_css(&current()));
    });
}

pub fn current() -> GraphColors {
    THEME.with(|theme| *theme.borrow()).unwrap_or_else(|| GraphColors::fallback(adw::StyleManager::default().is_dark()))
}

/// Draw again every widget that asked to be told, and give the badges the lane colours.
pub fn redraw() {
    refresh_badges();
    WIDGETS.with(|list| {
        list.borrow_mut().retain(|weak| match weak.upgrade() {
            Some(widget) => {
                widget.queue_draw();
                true
            }
            None => false,
        });
    });
}

/// The theme's colours, or None to go back to the fallback.
pub fn set(colors: Option<GraphColors>) {
    THEME.with(|theme| *theme.borrow_mut() = colors);
    redraw();
}

pub fn track(widget: &impl IsA<gtk::Widget>) {
    WIDGETS.with(|list| list.borrow_mut().push(widget.upcast_ref().downgrade()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(text: &str) -> Palette {
        Palette::parse(text, false)
    }

    #[test]
    fn the_lanes_take_the_terminal_colours_in_the_macos_order() {
        let colors = GraphColors::from_palette(&palette(
            "background = \"#0b1220\"\nforeground = \"#e3edf8\"\ncolor1 = \"#ff7088\"\ncolor2 = \"#5be3a0\"\ncolor3 = \"#f5d56b\"\ncolor4 = \"#6aa4ff\"\ncolor5 = \"#d38bff\"\ncolor6 = \"#54e1d2\"\n",
        ))
        .unwrap();
        let hex: Vec<String> = colors.lanes.iter().map(|c| c.hex()).collect();
        assert_eq!(hex, ["#6aa4ff", "#d38bff", "#54e1d2", "#f5d56b", "#ff7088", "#5be3a0"]);
        assert_eq!(colors.background.hex(), "#0b1220");
    }

    #[test]
    fn a_colour_too_close_to_the_background_is_pulled_towards_the_foreground() {
        let dark = GraphColors::from_palette(&palette(
            "background = \"#101010\"\nforeground = \"#f0f0f0\"\ncolor4 = \"#14233a\"\n",
        ))
        .unwrap();
        assert!(dark.lanes[0].contrast(dark.background) >= LEGIBLE, "{:?}", dark.lanes[0]);
        assert!(dark.lanes[0].0 > 0x14, "it moved towards the light foreground");
        let light = GraphColors::from_palette(&palette(
            "background = \"#ffffff\"\nforeground = \"#202020\"\ncolor3 = \"#fff4c2\"\n",
        ))
        .unwrap();
        assert!(light.lanes[3].contrast(light.background) >= LEGIBLE, "{:?}", light.lanes[3]);
        // One that reads already is left alone.
        let fine = GraphColors::from_palette(&palette(
            "background = \"#ffffff\"\nforeground = \"#202020\"\ncolor1 = \"#b00020\"\n",
        ))
        .unwrap();
        assert_eq!(fine.lanes[4].hex(), "#b00020");
    }

    #[test]
    fn each_lane_has_a_badge_rule_in_its_colour() {
        let css = badge_css(&GraphColors::fallback(true));
        assert_eq!(css.lines().count(), LANES);
        assert!(css.starts_with(".badge.lane-0 { color: #4da3ff; background: rgba(77, 163, 255, 0.12); border-color: rgba(77, 163, 255, 0.4); }"));
    }

    #[test]
    fn a_theme_without_a_background_or_foreground_gives_nothing() {
        assert!(GraphColors::from_palette(&palette("color1 = \"#ff0000\"\n")).is_none());
    }

    #[test]
    fn the_fallback_has_six_distinct_lanes_that_read_on_their_background() {
        for dark in [true, false] {
            let colors = GraphColors::fallback(dark);
            let mut seen: Vec<_> = colors.lanes.to_vec();
            seen.dedup();
            assert_eq!(seen.len(), LANES);
            assert!(colors.lanes.iter().all(|lane| lane.contrast(colors.background) >= LEGIBLE), "dark {dark}");
        }
    }
}
