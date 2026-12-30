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
use std::path::PathBuf;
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

/// Where the palette of the window comes from: the Omarchy theme (the system's own greys on a machine without one), the system's
/// greys with the macOS app's colours always, or a palette of its own in the format of an Omarchy theme's `colors.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Omarchy,
    Plain,
    Palette(String),
}

/// The stylesheets of a look: one for both appearances, and one for each. GTK's own `prefers-color-scheme` rule does not follow what
/// libadwaita forces, so the appearance is chosen here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sheets {
    pub all: String,
    pub dark: String,
    pub light: String,
}

impl Sheets {
    fn text(&self, dark: bool) -> String {
        format!("{}\n{}", self.all, if dark { &self.dark } else { &self.light })
    }
}

struct State {
    colors: gtk::CssProvider,
    // The stylesheet of the look, above everything else.
    extra: gtk::CssProvider,
    sheets: Sheets,
    source: Source,
    current: Option<PathBuf>,
    // The palette that is in use, for what is drawn outside the window.
    active: Option<Palette>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    static LISTENERS: RefCell<Vec<Rc<dyn Fn()>>> = RefCell::default();
}

// No palette: libadwaita's own colours under the macOS app's status colours, and the system's light or dark.
fn release(provider: &gtk::CssProvider) {
    provider.load_from_string("");
    graph_colors::set(None);
    diff_colors::clear_theme_base();
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::Default);
}

fn reload_extra(state: &State) {
    state.extra.load_from_string(&state.sheets.text(adw::StyleManager::default().is_dark()));
}

fn notify() {
    for listener in LISTENERS.with(|listeners| listeners.borrow().clone()) {
        listener();
    }
}

// Reads the palette of the source and puts it on. `keep` leaves the colours as they were when the Omarchy theme cannot be read (it
// is being replaced, or is broken), which is what a theme switch needs; a change of look wants the source's own answer.
fn refresh(keep: bool) {
    let done = STATE.with(|state| {
        let mut state = state.borrow_mut();
        let state = state.as_mut()?;
        let palette = match &state.source {
            Source::Omarchy => match &state.current {
                Some(dir) => match watch::read(dir) {
                    Some(palette) => Some(palette),
                    None if keep => return None,
                    None => None,
                },
                None => None,
            },
            Source::Plain => None,
            Source::Palette(text) => Some(Palette::parse(text, false)),
        };
        match &palette {
            Some(palette) => apply(&state.colors, palette),
            None => release(&state.colors),
        }
        state.active = palette;
        reload_extra(state);
        Some(())
    });
    if done.is_some() {
        notify();
    }
}

/// Puts a look on: where the palette comes from, and the stylesheet above it.
pub fn set_look(source: Source, sheets: Sheets) {
    STATE.with(|state| {
        if let Some(state) = state.borrow_mut().as_mut() {
            state.source = source;
            state.sheets = sheets;
        }
    });
    refresh(false);
}

/// The stylesheet a palette text gives, for a test.
#[cfg(test)]
pub fn stylesheet_of(text: &str) -> Option<String> {
    css::stylesheet(&Palette::parse(text, false))
}

#[cfg(test)]
pub fn palette_is_dark(text: &str) -> bool {
    Palette::parse(text, false).dark
}

/// Called after the Omarchy theme was switched and its colours are in place.
pub fn connect_changed(listener: impl Fn() + 'static) {
    LISTENERS.with(|listeners| listeners.borrow_mut().push(Rc::new(listener)));
}

/// The background, foreground, accent and green of the palette in use, as `#rrggbb`, for what is drawn outside the window (the icon).
pub fn icon_colors() -> Option<[String; 4]> {
    let palette = STATE.with(|state| state.borrow().as_ref().and_then(|state| state.active.clone()))?;
    let accent = palette.color("accent")?;
    Some([
        palette.color("background")?.hex(),
        palette.color("foreground")?.hex(),
        accent.hex(),
        palette.color("green").unwrap_or(accent).hex(),
    ])
}

// The colours picked in Settings sit one step above the theme and the tones, and are written again when one is picked or the scheme
// changes.
fn follow_picked_diff_colors(display: &gdk::Display) {
    let picked = gtk::CssProvider::new();
    picked.connect_parsing_error(|_, section, error| {
        eprintln!("picked css {}: {error}", section.start_location().lines())
    });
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
            tones.connect_parsing_error(|_, section, error| {
                eprintln!("tones css {}: {error}", section.start_location().lines())
            });
            defaults.connect_parsing_error(|_, section, error| {
                eprintln!("defaults css {}: {error}", section.start_location().lines())
            });
            gtk::style_context_add_provider_for_display(&display, &tones, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
            // One step under the theme's own sheet, so that a theme replaces these colours.
            gtk::style_context_add_provider_for_display(
                &display,
                &defaults,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION - 1,
            );
            retone(&tones, &defaults);
            adw::StyleManager::default().connect_dark_notify(move |_| retone(&tones, &defaults));
            follow_picked_diff_colors(&display);
        }
        adw::StyleManager::default().connect_dark_notify(|_| graph_colors::redraw());
        graph_colors::redraw();
        let Some(display) = gdk::Display::default() else { return };
        let (colors, extra) = (gtk::CssProvider::new(), gtk::CssProvider::new());
        colors.connect_parsing_error(|_, section, error| {
            eprintln!("theme css {}: {error}", section.start_location().lines())
        });
        extra.connect_parsing_error(|_, section, error| {
            eprintln!("look css line {}: {error}", section.start_location().lines() + 1)
        });
        gtk::style_context_add_provider_for_display(&display, &colors, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        // Above the colours the user picked for the diff, so that a look can restyle anything; those picks only name a few classes.
        gtk::style_context_add_provider_for_display(&display, &extra, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2);
        let current = watch::current_dir().filter(|dir| dir.is_dir());
        STATE.with(|state| {
            *state.borrow_mut() = Some(State {
                colors,
                extra,
                sheets: Sheets::default(),
                source: Source::Omarchy,
                current: current.clone(),
                active: None,
            })
        });
        refresh(true);
        // A change of the system's light or dark; a forced one arrives while the palette is being put on, which reloads the sheet itself.
        adw::StyleManager::default().connect_dark_notify(|_| {
            STATE.with(|state| {
                if let Ok(state) = state.try_borrow() {
                    state.as_ref().inspect(|state| reload_extra(state));
                }
            });
        });
        let Some(current) = current else { return };
        // Only the Omarchy source follows a switch of the theme.
        let monitor = watch::watch(&current, || {
            if STATE.with(|state| state.borrow().as_ref().is_some_and(|state| state.source == Source::Omarchy)) {
                refresh(true);
            }
        });
        *self.monitor.borrow_mut() = monitor;
    }
}

#[cfg(test)]
mod tests {
    use super::Sheets;

    #[test]
    fn the_sheet_of_an_appearance_follows_the_main_one() {
        let sheets = Sheets { all: "a".into(), dark: "d".into(), light: "l".into() };
        assert_eq!(sheets.text(true), "a\nd");
        assert_eq!(sheets.text(false), "a\nl");
    }
}
