//! The stylesheet that belongs to the app's own widgets. It uses libadwaita's colour names, so it follows the theme without knowing it.

use gtk::gdk;

pub fn load() {
    let Some(display) = gdk::Display::default() else { return };
    let provider = gtk::CssProvider::new();
    provider.connect_parsing_error(|_, section, error| {
        eprintln!("style.css line {}: {error}", section.start_location().lines() + 1)
    });
    provider.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}
