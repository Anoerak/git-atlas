//! The looks that come with the app. The files in `looks/` are the examples to copy from for a look of one's own.
//!
//! Two kinds. A look for a desktop (GNOME, Fedora, Bazzite, Windows) keeps the system's light or dark and changes the accent, the shapes
//! and a few greys, in a stylesheet with an extra one for the dark appearance. A palette look (Catppuccin, Nord, Dracula, Gruvbox) is a
//! colours file in the format of an Omarchy theme and decides light or dark itself.

use super::{AUTOMATIC, Look};
use crate::i18n::n_;
use crate::theme::{Sheets, Source};

const GNOME_CSS: &str = include_str!("../../looks/gnome.css");
const GNOME_DARK_CSS: &str = include_str!("../../looks/gnome-dark.css");
const FEDORA_CSS: &str = include_str!("../../looks/fedora.css");
const FEDORA_DARK_CSS: &str = include_str!("../../looks/fedora-dark.css");
const BAZZITE_CSS: &str = include_str!("../../looks/bazzite.css");
const BAZZITE_DARK_CSS: &str = include_str!("../../looks/bazzite-dark.css");
const WINDOWS_CSS: &str = include_str!("../../looks/windows.css");
const WINDOWS_DARK_CSS: &str = include_str!("../../looks/windows-dark.css");

const CATPPUCCIN_MOCHA: &str = include_str!("../../looks/catppuccin-mocha.toml");
const CATPPUCCIN_LATTE: &str = include_str!("../../looks/catppuccin-latte.toml");
const NORD: &str = include_str!("../../looks/nord.toml");
const DRACULA: &str = include_str!("../../looks/dracula.toml");
const GRUVBOX: &str = include_str!("../../looks/gruvbox.toml");

fn desktop(id: &str, name: &str, about: &str, all: String, dark: &str) -> Look {
    let sheets = Sheets { all, dark: dark.into(), light: String::new() };
    Look { id: id.into(), name: name.into(), about: about.into(), source: Source::Plain, sheets }
}

fn palette(id: &str, name: &str, about: &str, colors: &str) -> Look {
    Look {
        id: id.into(),
        name: name.into(),
        about: about.into(),
        source: Source::Palette(colors.into()),
        sheets: Sheets::default(),
    }
}

pub fn all() -> Vec<Look> {
    let gnome = || GNOME_CSS.to_string();
    vec![
        Look {
            id: AUTOMATIC.into(),
            name: n_("Automatic").into(),
            about: n_("The Omarchy theme when there is one, else the system's light or dark").into(),
            source: Source::Omarchy,
            sheets: Sheets::default(),
        },
        desktop(
            "gnome",
            "GNOME",
            n_("libadwaita's own accent and status colours, on the system's light or dark"),
            gnome(),
            GNOME_DARK_CSS,
        ),
        desktop(
            "fedora",
            "Fedora",
            n_(
                "The blue of the Fedora logo, on the GNOME look, with its dark blue in the header bar when the system is dark",
            ),
            format!("{}{}", gnome(), FEDORA_CSS),
            &format!("{GNOME_DARK_CSS}{FEDORA_DARK_CSS}"),
        ),
        desktop(
            "bazzite",
            "Bazzite",
            n_("The blue to violet of the Bazzite logo, the violet as the accent, on the system's light or dark"),
            BAZZITE_CSS.into(),
            BAZZITE_DARK_CSS,
        ),
        desktop(
            "windows",
            "Windows",
            n_("Flat greys, a blue accent and Fluent's corner radii of 4 and 8 pixels, on the system's light or dark"),
            WINDOWS_CSS.into(),
            WINDOWS_DARK_CSS,
        ),
        palette("catppuccin-mocha", "Catppuccin Mocha", n_("Soft dark, with a pastel blue accent"), CATPPUCCIN_MOCHA),
        palette("catppuccin-latte", "Catppuccin Latte", n_("The light flavour of Catppuccin"), CATPPUCCIN_LATTE),
        palette("nord", "Nord", n_("Cool arctic blues and greys, dark"), NORD),
        palette("dracula", "Dracula", n_("Dark purple with a violet accent"), DRACULA),
        palette("gruvbox", "Gruvbox", n_("Warm dark browns with an orange accent"), GRUVBOX),
    ]
}
