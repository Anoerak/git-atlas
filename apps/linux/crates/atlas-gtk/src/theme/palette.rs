//! The palette of an Omarchy theme: `colors.toml` resolved with the same cascade as `omarchy-theme-color`, so a theme that only
//! defines the ANSI names, or only some of the shades, gets the colours every other Omarchy app sees.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Rgb = Rgb(0, 0, 0);
    pub const WHITE: Rgb = Rgb(255, 255, 255);

    /// `#rrggbb` only. Other forms a theme may hold (gradients, rgba lists) are not colours of the palette.
    pub fn parse(text: &str) -> Option<Rgb> {
        let hex = text.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(hex, 16).ok()?;
        Some(Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
    }

    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    /// `percent` of `other` in the result, rounded as `omarchy-theme-color` does it.
    pub fn mix(self, other: Rgb, percent: u32) -> Rgb {
        let channel = |a: u8, b: u8| ((a as u32 * (100 - percent) + b as u32 * percent + 50) / 100) as u8;
        Rgb(channel(self.0, other.0), channel(self.1, other.1), channel(self.2, other.2))
    }

    fn luminance(self) -> f64 {
        let linear = |c: u8| {
            let c = c as f64 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(self.0) + 0.7152 * linear(self.1) + 0.0722 * linear(self.2)
    }

    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

#[derive(Clone, Debug)]
pub struct Palette {
    values: HashMap<String, String>,
    pub dark: bool,
}

// The script mixes with black when a value is not six hex digits.
fn hex_or_black(text: &str) -> Rgb {
    Rgb::parse(&format!("#{}", text.trim_start_matches('#'))).unwrap_or(Rgb::BLACK)
}

fn mixed(from: &str, to: Rgb, percent: u32) -> String {
    hex_or_black(from).mix(to, percent).hex()
}

fn wanted_key(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn wanted_value(value: &str) -> bool {
    value.bytes().all(|b| b.is_ascii_alphanumeric() || b"#(),._+/% -".contains(&b))
}

fn read_pairs(text: &str) -> HashMap<String, String> {
    let mut pairs = HashMap::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let key: String = key.chars().filter(|c| !matches!(c, '"' | '\'' | ' ')).collect();
        if key.starts_with('#') {
            continue;
        }
        let value = match value.find(['"', '\'']) {
            Some(open) => {
                let rest = &value[open + 1..];
                rest[..rest.find(['"', '\'']).unwrap_or(rest.len())].to_string()
            }
            None => value.trim().to_string(),
        };
        if wanted_key(&key) && wanted_value(&value) {
            pairs.insert(key, value);
        }
    }
    pairs
}

struct Cascade(HashMap<String, String>);

impl Cascade {
    fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", String::as_str)
    }

    fn first(&self, keys: &[&str]) -> String {
        keys.iter().map(|key| self.get(key)).find(|value| !value.is_empty()).unwrap_or("").to_string()
    }

    fn set(&mut self, key: &str, value: String) {
        self.0.insert(key.to_string(), value);
    }

    // The key takes the other one's value when it has none (an empty value counts as none).
    fn alias(&mut self, key: &str, from: &str) {
        if self.get(key).is_empty() {
            self.set(key, self.get(from).to_string());
        }
    }

    fn fill(&mut self, key: &str, keys: &[&str]) {
        if self.get(key).is_empty() {
            self.set(key, self.first(keys));
        }
    }

    fn derive(&mut self, key: &str, from: &str, with: Rgb, percent: u32) {
        if self.get(key).is_empty() {
            self.set(key, mixed(self.get(from), with, percent));
        }
    }
}

const SHORT_NAMES: [(&str, &str); 8] = [
    ("background", "bg"),
    ("dark_background", "dark_bg"),
    ("darker_background", "darker_bg"),
    ("lighter_background", "lighter_bg"),
    ("foreground", "fg"),
    ("dark_foreground", "dark_fg"),
    ("light_foreground", "light_fg"),
    ("bright_foreground", "bright_fg"),
];

const ANSI: [(&str, &str); 12] = [
    ("red", "color1"),
    ("green", "color2"),
    ("yellow", "color3"),
    ("blue", "color4"),
    ("magenta", "color5"),
    ("cyan", "color6"),
    ("bright_red", "color9"),
    ("bright_green", "color10"),
    ("bright_yellow", "color11"),
    ("bright_blue", "color12"),
    ("bright_magenta", "color13"),
    ("bright_cyan", "color14"),
];

const ANSI_NAMES: [&str; 16] = [
    "background",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "foreground",
    "muted",
    "bright_red",
    "bright_green",
    "bright_yellow",
    "bright_blue",
    "bright_magenta",
    "bright_cyan",
    "bright_foreground",
];

fn resolve(raw: HashMap<String, String>, light_marker: bool) -> HashMap<String, String> {
    let mut c = Cascade(raw);
    for (key, short) in SHORT_NAMES {
        c.alias(key, short);
    }
    c.alias("background", "color0");
    c.alias("foreground", "color7");
    for (key, ansi) in [("color0", "background"), ("color7", "foreground")] {
        if !c.get(ansi).is_empty() {
            c.set(key, c.get(ansi).to_string());
        }
    }
    for (key, ansi) in ANSI {
        c.alias(key, ansi);
    }
    c.alias("magenta", "purple");
    c.alias("bright_magenta", "bright_purple");

    c.fill("light_foreground", &["color7", "foreground"]);
    c.fill("bright_foreground", &["color15", "foreground"]);
    c.set("cursor", c.get("bright_foreground").to_string());
    c.fill("lighter_background", &["color0", "background"]);
    c.fill("dark_foreground", &["color8", "foreground"]);
    c.fill("muted", &["color8", "dark_foreground"]);
    c.fill("selection", &["selection_background", "color8", "color0", "background"]);
    c.fill("selection_background", &["selection"]);
    c.fill("selection_foreground", &["bright_foreground"]);
    c.fill("orange", &["yellow"]);
    c.derive("brown", "orange", Rgb::BLACK, 50);

    c.derive("dark_background", "background", Rgb::BLACK, 25);
    c.derive("darker_background", "background", Rgb::BLACK, 50);
    for (bright, base) in [
        ("bright_red", "red"),
        ("bright_yellow", "yellow"),
        ("bright_green", "green"),
        ("bright_cyan", "cyan"),
        ("bright_blue", "blue"),
        ("bright_magenta", "magenta"),
    ] {
        c.derive(bright, base, Rgb::WHITE, 20);
    }
    c.alias("purple", "magenta");
    c.alias("bright_purple", "bright_magenta");
    for (n, name) in ANSI_NAMES.iter().enumerate() {
        c.alias(&format!("color{n}"), name);
    }
    c.alias("accent", "color4");
    for (key, short) in SHORT_NAMES {
        if !c.get(key).is_empty() {
            c.set(short, c.get(key).to_string());
        }
    }

    c.alias("mode", "theme_type");
    if c.get("mode").is_empty() {
        let background = c.get("background").to_string();
        let light =
            light_marker || Rgb::parse(&background).is_some_and(|rgb| rgb.0 as u32 + rgb.1 as u32 + rgb.2 as u32 > 382);
        c.set("mode", if light { "light" } else { "dark" }.to_string());
    }
    c.set("theme_type", c.get("mode").to_string());
    c.0
}

impl Palette {
    /// `light_marker` is the `light.mode` file some older themes keep beside `colors.toml`.
    pub fn parse(text: &str, light_marker: bool) -> Self {
        let values = resolve(read_pairs(text), light_marker);
        let dark = values.get("mode").is_none_or(|mode| mode != "light");
        Self { values, dark }
    }

    pub fn color(&self, key: &str) -> Option<Rgb> {
        self.values.get(key).and_then(|value| Rgb::parse(value))
    }

    #[cfg(test)]
    pub fn values(&self) -> &HashMap<String, String> {
        &self.values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THE_ONE: &str = "mode = \"dark\"\n\naccent = \"#54e1d2\"\nbackground = \"#0b1220\"\nforeground = \"#e3edf8\"\nred = \"#ff7088\"\nyellow = \"#f2d36e\"\nblue = \"#79adff\"\ngreen = \"#9be58a\"\ncyan = \"#66d9ef\"\nmagenta = \"#ce9dff\"\n";

    #[test]
    fn a_theme_gets_the_shades_it_does_not_define() {
        let palette = Palette::parse(THE_ONE, false);
        let color = |key: &str| palette.values()[key].clone();
        assert_eq!(color("accent"), "#54e1d2");
        // 25 and 50 percent toward black, 20 percent toward white, 50 percent of orange (= yellow) toward black.
        assert_eq!(color("dark_background"), "#080e18");
        assert_eq!(color("darker_background"), "#060910");
        assert_eq!(color("bright_red"), "#ff8da0");
        assert_eq!(color("orange"), "#f2d36e");
        assert_eq!(color("brown"), "#796a37");
        assert_eq!(color("color1"), "#ff7088");
        assert_eq!(color("color15"), "#e3edf8");
        assert!(palette.dark);
    }

    #[test]
    fn a_theme_with_only_ansi_names_resolves_through_them() {
        let ansi: String =
            (0..16).map(|n| format!("color{n} = \"#{:02x}{:02x}{:02x}\"\n", n * 10, n * 3, 255 - n * 10)).collect();
        let palette = Palette::parse(&ansi, false);
        assert_eq!(palette.color("background"), Some(Rgb(0, 0, 255)));
        assert_eq!(palette.color("red"), palette.color("color1"));
        assert_eq!(palette.color("bright_blue"), palette.color("color12"));
        assert_eq!(palette.color("foreground"), palette.color("color7"));
        assert_eq!(palette.color("accent"), palette.color("color4"));
        assert_eq!(palette.color("muted"), palette.color("color8"));
    }

    #[test]
    fn the_short_names_and_the_mode_rules() {
        let short = Palette::parse("bg = \"#ffffff\"\nfg = \"#000000\"\n", false);
        assert_eq!(short.color("background"), Some(Rgb(255, 255, 255)));
        assert!(!short.dark, "a light background is a light theme");
        assert!(Palette::parse("background = \"#202020\"\n", false).dark);
        assert!(!Palette::parse("background = \"#202020\"\n", true).dark, "light.mode beside the file");
        assert!(
            !Palette::parse("mode = \"light\"\nbackground = \"#000000\"\n", false).dark,
            "mode wins over luminance"
        );
        assert!(!Palette::parse("theme_type = \"light\"\nbackground = \"#000000\"\n", false).dark);
    }

    #[test]
    fn comments_quotes_sections_and_bad_values() {
        let text = "# a comment\n[colors]\nbackground = '#101010'  # inline\n\"foreground\" = \"#eeeeee\"\naccent = \"red;rm\"\nred = \"#ff0000\"\n";
        let palette = Palette::parse(text, false);
        assert_eq!(palette.color("background"), Some(Rgb(16, 16, 16)));
        assert_eq!(palette.color("foreground"), Some(Rgb(238, 238, 238)));
        // A value with a character outside the allowed set is dropped, so the accent falls back to blue, which falls back to nothing.
        assert_eq!(palette.color("accent"), None);
        assert_eq!(palette.color("red"), Some(Rgb(255, 0, 0)));
    }

    #[test]
    fn mixing_rounds_like_the_shell_script() {
        assert_eq!(Rgb(11, 18, 32).mix(Rgb::BLACK, 25), Rgb(8, 14, 24));
        assert_eq!(Rgb(255, 112, 136).mix(Rgb::WHITE, 20), Rgb(255, 141, 160));
        assert_eq!(Rgb::parse("#12345"), None);
        assert_eq!(Rgb::parse("12345g"), None);
    }

    // The resolver Omarchy itself runs, on every theme it ships, the user's own and the current one, and on a theme with only ANSI
    // names and one with short names.
    #[test]
    fn resolves_like_omarchy_theme_color() {
        let tool = "omarchy-theme-color";
        if std::process::Command::new(tool).arg("--help").output().is_err() {
            eprintln!("skipped: {tool} is not installed");
            return;
        }
        let scratch = std::env::temp_dir().join(format!("atlas-theme-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).unwrap();
        let ansi: String =
            (0..16).map(|n| format!("color{n} = \"#{:02x}{:02x}{:02x}\"\n", n * 10, n * 3, 255 - n * 10)).collect();
        let samples = [
            ("ansi.toml", ansi),
            (
                "short.toml",
                "bg = \"#fafafa\"\nfg = \"#111111\"\ndark_bg = \"#eeeeee\"\nred = \"#aa0000\"\n".to_string(),
            ),
        ];
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        for (name, text) in samples {
            std::fs::write(scratch.join(name), text).unwrap();
            files.push(scratch.join(name));
        }
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
        let folders = [std::path::PathBuf::from("/usr/share/omarchy/themes"), home.join(".config/omarchy/themes")];
        for themes in folders.iter().filter_map(|folder| std::fs::read_dir(folder).ok()) {
            files.extend(themes.flatten().map(|entry| entry.path().join("colors.toml")).filter(|path| path.is_file()));
        }
        let current = home.join(".local/state/omarchy/current/theme/colors.toml");
        if current.is_file() {
            files.push(current);
        }
        for file in &files {
            let out = std::process::Command::new(tool).arg("--file").arg(file).arg("--all").output().unwrap();
            let expected: HashMap<String, String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .filter(|(_, value)| !value.is_empty())
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect();
            let marker = file.parent().unwrap().join("light.mode").exists();
            let palette = Palette::parse(&std::fs::read_to_string(file).unwrap(), marker);
            let got: HashMap<String, String> =
                palette.values().iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| (k.clone(), v.clone())).collect();
            assert_eq!(got, expected, "{}", file.display());
        }
        eprintln!("compared {} files", files.len());
        let _ = std::fs::remove_dir_all(&scratch);
    }
}
