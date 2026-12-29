//! The app's icon in several styles, so that it fits the desktop it runs on, chosen in Settings. A variant is one picture; the one for
//! attention is the same with an amber dot, made here. The launcher, the window and the tray read the icon by its name from the icon
//! theme, so choosing a variant writes the two files under that name in the user's icon folder, which comes before any system one.

use crate::i18n::n_;

mod install;

pub use install::{apply, preview, preview_attention};

/// Follows the choice in Settings: the saved variant is put on disk now, and again when the choice changes and, for the one that
/// follows the theme, when the colours do.
pub fn start() {
    let settings = crate::settings::shared();
    let put = || {
        if let Err(error) = apply(&crate::settings::shared().app_icon()) {
            eprintln!("git-atlas: the app icon was not written: {error}");
        }
    };
    put();
    settings.connect_app_icon_notify(move |_| put());
    crate::theme::connect_changed(move || {
        if by_id(&crate::settings::shared().app_icon()).follows_theme() {
            put();
        }
    });
}

pub const DEFAULT: &str = "default";

/// The colours the Omarchy variant is drawn in, as `#rrggbb`: the tile, the lines' light end, the main line and the branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Colors {
    pub bg: String,
    pub fg: String,
    pub accent: String,
    pub second: String,
}

impl Colors {
    /// Omarchy's own default theme, for a machine that has none.
    pub fn tokyo_night() -> Self {
        Self { bg: "#1a1b26".into(), fg: "#a9b1d6".into(), accent: "#7aa2f7".into(), second: "#9ece6a".into() }
    }
}

pub struct Variant {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    app: &'static str,
    // The default has its own file for attention; the others get the dot drawn over the same picture.
    attention: Option<&'static str>,
    // The colour of the ring that sets the dot off the tile: the tile's own colour where the dot sits.
    ring: &'static str,
}

const AMBER: &str = "#f5a623";

pub const ALL: [Variant; 7] = [
    Variant {
        id: DEFAULT,
        name: n_("Default"),
        about: n_("Dark tile, blue and teal lines"),
        app: include_str!("../../../../data/dev.gitatlas.GitAtlas.svg"),
        attention: Some(include_str!("../../../../data/dev.gitatlas.GitAtlas-attention.svg")),
        ring: "#0d1118",
    },
    Variant {
        id: "omarchy",
        name: "Omarchy",
        about: n_("Flat, in the colours of the current Omarchy theme"),
        app: include_str!("../../icons/variants/omarchy.svg"),
        attention: None,
        ring: "@bg@",
    },
    Variant {
        id: "gnome",
        name: "GNOME",
        about: n_("Adwaita blue tile, white lines"),
        app: include_str!("../../icons/variants/gnome.svg"),
        attention: None,
        ring: "#5295e6",
    },
    // The pictures of the next three are drawn in the colours of each system and are not its logo.
    Variant {
        id: "fedora",
        name: "Fedora",
        about: n_("Blue tile in the colours of the Fedora logo, white lines"),
        app: include_str!("../../icons/variants/fedora.svg"),
        attention: None,
        ring: "#3864a5",
    },
    Variant {
        id: "bazzite",
        name: "Bazzite",
        about: n_("Blue to violet tile in the colours of the Bazzite logo, white lines"),
        app: include_str!("../../icons/variants/bazzite.svg"),
        attention: None,
        ring: "#6b31d6",
    },
    Variant {
        id: "windows",
        name: "Windows",
        about: n_("Light tile with a thin edge, lines in Fluent blues"),
        app: include_str!("../../icons/variants/windows.svg"),
        attention: None,
        ring: "#f7f8fa",
    },
    Variant {
        id: "mono",
        name: n_("Mono"),
        about: n_("Graphite tile, one light colour"),
        app: include_str!("../../icons/variants/mono.svg"),
        attention: None,
        ring: "#2b2b2b",
    },
];

/// The variant with this id; the default for one that is not known (a settings file from a newer version).
pub fn by_id(id: &str) -> &'static Variant {
    ALL.iter().find(|variant| variant.id == id).unwrap_or(&ALL[0])
}

fn fill(svg: &str, colors: &Colors) -> String {
    svg.replace("@bg@", &colors.bg)
        .replace("@fg@", &colors.fg)
        .replace("@accent@", &colors.accent)
        .replace("@second@", &colors.second)
}

impl Variant {
    pub fn app_svg(&self, colors: &Colors) -> String {
        fill(self.app, colors)
    }

    pub fn attention_svg(&self, colors: &Colors) -> String {
        if let Some(own) = self.attention {
            return fill(own, colors);
        }
        let dot = format!(
            "    <circle cx=\"198\" cy=\"58\" r=\"40\" fill=\"{}\"/>\n    <circle cx=\"198\" cy=\"58\" r=\"30\" fill=\"{AMBER}\"/>\n</svg>\n",
            self.ring
        );
        let app = fill(self.app, colors);
        let body = app.trim_end().strip_suffix("</svg>").unwrap_or(&app).trim_end();
        fill(&format!("{body}\n{dot}"), colors)
    }

    /// Whether the picture follows the colours of the desktop's theme, so that it is drawn again when the theme changes.
    pub fn follows_theme(&self) -> bool {
        self.app.contains("@accent@")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors() -> Colors {
        Colors { bg: "#101820".into(), fg: "#eeeeee".into(), accent: "#ff8800".into(), second: "#00cc66".into() }
    }

    #[test]
    fn the_default_is_the_picture_that_is_installed_and_is_found_for_an_unknown_id() {
        assert_eq!(ALL[0].id, DEFAULT);
        assert_eq!(by_id("no such variant").id, DEFAULT);
        assert_eq!(by_id("gnome").id, "gnome");
        let ids: Vec<&str> = ALL.iter().map(|variant| variant.id).collect();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "every id once");
    }

    #[test]
    fn every_picture_is_a_whole_svg_with_no_marker_left() {
        for variant in &ALL {
            for svg in [variant.app_svg(&colors()), variant.attention_svg(&colors())] {
                assert!(svg.trim_start().starts_with("<svg"), "{}", variant.id);
                assert!(svg.trim_end().ends_with("</svg>"), "{}", variant.id);
                assert_eq!(svg.matches("<svg").count(), 1, "{}", variant.id);
                assert!(!svg.contains('@'), "{} keeps a marker", variant.id);
                assert!(svg.contains("viewBox=\"0 0 256 256\""), "{}", variant.id);
            }
        }
    }

    #[test]
    fn only_the_omarchy_picture_takes_the_colours_of_the_theme() {
        let omarchy = by_id("omarchy").app_svg(&colors());
        for color in ["#101820", "#eeeeee", "#ff8800", "#00cc66"] {
            assert!(omarchy.contains(color), "{color}");
        }
        assert!(by_id("omarchy").follows_theme());
        for id in [DEFAULT, "gnome", "fedora", "bazzite", "windows", "mono"] {
            assert!(!by_id(id).follows_theme(), "{id}");
            assert_eq!(
                by_id(id).app_svg(&colors()),
                by_id(id).app_svg(&Colors::tokyo_night()),
                "{id} does not depend on the theme"
            );
        }
    }

    #[test]
    fn attention_is_the_same_picture_with_an_amber_dot_and_the_default_keeps_its_own_file() {
        for variant in &ALL {
            let attention = variant.attention_svg(&colors());
            assert!(attention.contains(AMBER), "{}", variant.id);
            assert!(!variant.app_svg(&colors()).contains(AMBER), "{} has no dot without attention", variant.id);
        }
        let gnome = by_id("gnome");
        assert!(
            gnome
                .attention_svg(&colors())
                .starts_with(gnome.app_svg(&colors()).trim_end().trim_end_matches("</svg>").trim_end())
        );
        assert_eq!(
            by_id(DEFAULT).attention_svg(&colors()),
            include_str!("../../../../data/dev.gitatlas.GitAtlas-attention.svg")
        );
        // On the Omarchy picture the ring around the dot is the tile's colour, so it is part of the theme too.
        assert!(by_id("omarchy").attention_svg(&colors()).contains("r=\"40\" fill=\"#101820\""));
    }
}
