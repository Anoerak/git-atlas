//! Looks of one's own: a folder in `~/.config/git-atlas/looks/` with a `look.css`, and optionally a `look-dark.css` and a
//! `look-light.css` that are added in that appearance, a `colors.toml` in the format of an Omarchy theme (so a theme's file can be
//! copied as it is) and a `look.ini` that names it. Without a `colors.toml` the look takes the
//! colours of the Omarchy theme, as Automatic does, and only changes what its CSS says.

use std::fs;
use std::path::{Path, PathBuf};

use gtk::glib;

use super::Look;
use crate::i18n::n_;
use crate::theme::{Sheets, Source};

// A look is a few dozen lines: a file far past that is not one, and is left unread.
const CSS_MAX: u64 = 256 * 1024;
const COLORS_MAX: u64 = 16 * 1024;
const PREFIX: &str = "user:";

pub fn folder() -> PathBuf {
    glib::user_config_dir().join("git-atlas").join("looks")
}

// The text of a regular file of at most `max` bytes. A link or anything else is not read.
fn read_small(path: &Path, max: u64) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > max {
        return None;
    }
    fs::read_to_string(path).ok()
}

fn ini(dir: &Path) -> (Option<String>, Option<String>) {
    let keys = glib::KeyFile::new();
    if read_small(&dir.join("look.ini"), COLORS_MAX)
        .is_none_or(|text| keys.load_from_data(&text, glib::KeyFileFlags::NONE).is_err())
    {
        return (None, None);
    }
    let text =
        |key| keys.string("look", key).ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty());
    (text("name"), text("about"))
}

/// The look in this folder; None when it has no readable `look.css`.
pub fn read_look(dir: &Path) -> Option<Look> {
    let folder_name = dir.file_name()?.to_str()?.to_string();
    if folder_name.starts_with('.') {
        return None;
    }
    let all = read_small(&dir.join("look.css"), CSS_MAX)?;
    let sheet = |file: &str| read_small(&dir.join(file), CSS_MAX).unwrap_or_default();
    let sheets = Sheets { all, dark: sheet("look-dark.css"), light: sheet("look-light.css") };
    let source = read_small(&dir.join("colors.toml"), COLORS_MAX).map_or(Source::Omarchy, Source::Palette);
    let (name, about) = ini(dir);
    Some(Look {
        id: format!("{PREFIX}{folder_name}"),
        name: name.unwrap_or(folder_name),
        about: about.unwrap_or_else(|| n_("Your own look").into()),
        source,
        sheets,
    })
}

/// Every look in the folder, by name.
pub fn read_all(root: &Path) -> Vec<Look> {
    let Ok(entries) = fs::read_dir(root) else { return Vec::new() };
    let mut looks: Vec<Look> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| read_look(&entry.path()))
        .collect();
    looks.sort_by_key(|look| look.name.to_lowercase());
    looks
}

/// The folder of a user look's id, for watching it.
pub fn dir_of(id: &str) -> Option<PathBuf> {
    let name = id.strip_prefix(PREFIX)?;
    (!name.is_empty() && !name.contains('/') && !name.starts_with('.')).then(|| folder().join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("git-atlas-looks-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(dir: &Path, name: &str, text: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(name), text).unwrap();
    }

    #[test]
    fn a_folder_with_only_a_css_file_is_a_look_that_keeps_the_theme_colours() {
        let root = scratch("css-only");
        write(&root.join("mine"), "look.css", "button { border-radius: 2px; }");
        let look = read_look(&root.join("mine")).unwrap();
        assert_eq!((look.id.as_str(), look.name.as_str(), look.about.as_str()), ("user:mine", "mine", "Your own look"));
        assert_eq!(look.source, Source::Omarchy);
        assert!(look.sheets.all.contains("2px") && look.sheets.dark.is_empty() && look.sheets.light.is_empty());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn colours_and_a_name_are_read_when_they_are_there() {
        let root = scratch("full");
        let dir = root.join("night");
        write(&dir, "look.css", "");
        write(&dir, "colors.toml", "background = \"#000000\"\n");
        write(&dir, "look.ini", "[look]\nname = Night shift\nabout = Black and amber\n");
        let look = read_look(&dir).unwrap();
        assert_eq!((look.name.as_str(), look.about.as_str()), ("Night shift", "Black and amber"));
        assert_eq!(look.source, Source::Palette("background = \"#000000\"\n".into()));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_sheet_for_one_appearance_is_read_beside_the_main_one() {
        let root = scratch("appearances");
        let dir = root.join("both");
        write(&dir, "look.css", "a {}");
        write(&dir, "look-dark.css", "b {}");
        write(&dir, "look-light.css", "c {}");
        let look = read_look(&dir).unwrap();
        assert_eq!(
            (look.sheets.all.as_str(), look.sheets.dark.as_str(), look.sheets.light.as_str()),
            ("a {}", "b {}", "c {}")
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_is_not_a_look_is_left_out() {
        let root = scratch("not");
        write(&root.join("no-css"), "colors.toml", "background = \"#000000\"\n");
        write(&root.join(".hidden"), "look.css", "");
        write(&root.join("huge"), "look.css", &"a".repeat(CSS_MAX as usize + 1));
        write(&root.join("broken-ini"), "look.css", "");
        write(&root.join("broken-ini"), "look.ini", "[[[ not an ini");
        fs::write(root.join("stray-file"), "x").unwrap();
        let names: Vec<String> = read_all(&root).into_iter().map(|look| look.id).collect();
        assert_eq!(names, vec!["user:broken-ini"], "an unreadable ini only loses the name");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_linked_css_file_is_not_followed() {
        let root = scratch("link");
        let dir = root.join("linked");
        fs::create_dir_all(&dir).unwrap();
        write(&root, "secret.txt", "not a stylesheet");
        std::os::unix::fs::symlink(root.join("secret.txt"), dir.join("look.css")).unwrap();
        assert!(read_look(&dir).is_none());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn looks_come_sorted_by_name_and_an_id_names_its_folder_only() {
        let root = scratch("sorted");
        for name in ["zeta", "Alpha", "mid"] {
            write(&root.join(name), "look.css", "");
        }
        let names: Vec<String> = read_all(&root).into_iter().map(|look| look.name).collect();
        assert_eq!(names, vec!["Alpha", "mid", "zeta"]);
        assert!(dir_of("user:mine").is_some());
        for bad in ["nord", "user:", "user:../x", "user:.hidden"] {
            assert!(dir_of(bad).is_none(), "{bad}");
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
