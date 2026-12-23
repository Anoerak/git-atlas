//! Follows the Omarchy theme: the window gets the theme's colours at start and again whenever the theme is switched.
//! Nothing here runs without Omarchy's state folder, and a theme that cannot be read leaves the colours as they were.

mod css;
mod defaults;
pub mod diff_colors;
pub mod graph_colors;
mod palette;
mod tones;
mod watch;

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use gtk::{gdk, gio};

use graph_colors::GraphColors;
use palette::Palette;

// The fills and the base colours that depend on the light or dark scheme, written again when the scheme changes.
fn retone(tones: &gtk::CssProvider, defaults: &gtk::CssProvider) {
    let dark = adw::StyleManager::default().is_dark();
    tones.load_from_string(&tones::stylesheet(dark));
    defaults.load_from_string(&defaults::stylesheet(dark));
}

#[derive(Default)]
pub struct Theme {
    monitor: RefCell<Option<gio::FileMonitor>>,
}

// One provider for the whole display, reloaded on a switch.
fn apply(provider: &gtk::CssProvider, palette: &Palette) {
    let Some(sheet) = css::stylesheet(palette) else { return };
    provider.load_from_string(&sheet);
    graph_colors::set(GraphColors::from_palette(palette));
    // What a diff shows when no colour is picked, for the pickers in Settings.
    if let Some(accent) = palette.color("accent") {
        let base = |key: &str| palette.color(key).unwrap_or(accent);
        diff_colors::set_theme_base(palette.dark, base("green"), base("red"));
    }
    // The theme says light or dark, and the system setting follows it a moment later: do not wait for it.
    let scheme = if palette.dark { adw::ColorScheme::ForceDark } else { adw::ColorScheme::ForceLight };
    adw::StyleManager::default().set_color_scheme(scheme);
}

fn reload(provider: &gtk::CssProvider, current: &Path) {
    if let Some(palette) = watch::read(current) {
        apply(provider, &palette);
    }
}

// The colours picked in Settings sit one step above the theme and the tones, and are written again when one is picked or the scheme
// changes.
fn follow_picked_diff_colors(display: &gdk::Display) {
    let picked = gtk::CssProvider::new();
    picked.connect_parsing_error(|_, section, error| eprintln!("picked css {}: {error}", section.start_location().lines()));
    gtk::style_context_add_provider_for_display(display, &picked, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
    let repaint = move || {
        let dark = adw::StyleManager::default().is_dark();
        let (added, removed) = crate::settings::shared().diff_override(dark);
        picked.load_from_string(&diff_colors::stylesheet(dark, &added, &removed));
    };
    repaint();
    adw::StyleManager::default().connect_dark_notify({
        let repaint = repaint.clone();
        move |_| repaint()
    });
    crate::settings::shared().connect_diff_colors_changed(move |_| repaint());
}

impl Theme {
    pub fn start(self: &Rc<Self>) {
        // Without an Omarchy theme the lanes follow the system's light or dark setting.
        if let Some(display) = gdk::Display::default() {
            let (tones, defaults) = (gtk::CssProvider::new(), gtk::CssProvider::new());
            tones.connect_parsing_error(|_, section, error| eprintln!("tones css {}: {error}", section.start_location().lines()));
            defaults.connect_parsing_error(|_, section, error| eprintln!("defaults css {}: {error}", section.start_location().lines()));
            gtk::style_context_add_provider_for_display(&display, &tones, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
            // One step under the theme's own sheet, so that a theme replaces these colours.
            gtk::style_context_add_provider_for_display(&display, &defaults, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION - 1);
            retone(&tones, &defaults);
            adw::StyleManager::default().connect_dark_notify(move |_| retone(&tones, &defaults));
            follow_picked_diff_colors(&display);
        }
        adw::StyleManager::default().connect_dark_notify(|_| graph_colors::redraw());
        graph_colors::redraw();
        let Some(current) = watch::current_dir().filter(|dir| dir.is_dir()) else { return };
        let Some(display) = gdk::Display::default() else { return };
        let provider = gtk::CssProvider::new();
        provider.connect_parsing_error(|_, section, error| eprintln!("theme css {}: {error}", section.start_location().lines()));
        gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        reload(&provider, &current);
        let monitor = watch::watch(&current.clone(), move || reload(&provider, &current));
        *self.monitor.borrow_mut() = monitor;
    }
}
