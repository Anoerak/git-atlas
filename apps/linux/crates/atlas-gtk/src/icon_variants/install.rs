//! Writing the chosen picture where the icon theme finds it, and a preview of each for Settings.

use std::path::{Path, PathBuf};
use std::{fs, io};

use gtk::{gio, glib};

use super::{Colors, DEFAULT, Variant, by_id};

const APP: &str = "dev.gitatlas.GitAtlas.svg";
const ATTENTION: &str = "dev.gitatlas.GitAtlas-attention.svg";

/// The user's icon folder for the app: it comes before the system's in the icon theme's search, so it works for a packaged install too.
fn folder() -> PathBuf {
    glib::user_data_dir().join("icons/hicolor/scalable/apps")
}

fn colors() -> Colors {
    match crate::theme::icon_colors() {
        Some([bg, fg, accent, second]) => Colors { bg, fg, accent, second },
        None => Colors::tokyo_night(),
    }
}

// The file, whole or not at all: a host that reads it while it is written never sees half of it.
fn put(dir: &Path, name: &str, text: &str) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let staged = dir.join(format!(".{name}.new"));
    fs::write(&staged, text)?;
    fs::rename(&staged, dir.join(name))
}

/// Writes the variant into `dir`. The default is only written over a file that is there and differs (what an earlier choice left):
/// a system that ships the icon needs no copy of it. True when something was written.
pub(super) fn write(dir: &Path, variant: &Variant, colors: &Colors) -> io::Result<bool> {
    let mut changed = false;
    for (name, text) in [(APP, variant.app_svg(colors)), (ATTENTION, variant.attention_svg(colors))] {
        let current = fs::read_to_string(dir.join(name)).ok();
        let wanted = if variant.id == DEFAULT {
            current.as_ref().is_some_and(|text_now| *text_now != text)
        } else {
            current.as_deref() != Some(&text)
        };
        if wanted {
            put(dir, name, &text)?;
            changed = true;
        }
    }
    Ok(changed)
}

// Qt and GTK read the icon cache of the folder when there is one and it is newer than the folder: it is made again, as the installer does.
fn refresh_cache() {
    let hicolor = glib::user_data_dir().join("icons/hicolor");
    if !hicolor.join("icon-theme.cache").exists() {
        return;
    }
    let flags = gio::SubprocessFlags::STDOUT_SILENCE | gio::SubprocessFlags::STDERR_SILENCE;
    // No program of that name is not an error: the cache stays as it was and the host looks again when it next starts.
    let _ = gio::Subprocess::newv(
        &["gtk-update-icon-cache".as_ref(), "-q".as_ref(), "-t".as_ref(), hicolor.as_os_str()],
        flags,
    );
}

/// Makes the icon on disk the chosen one, and tells the tray when it changed. Called at start, when the choice changes and, for the
/// variant that follows the theme, when the theme does.
pub fn apply(id: &str) -> io::Result<bool> {
    let variant = by_id(id);
    let changed = write(&folder(), variant, &colors())?;
    if changed {
        refresh_cache();
        crate::tray::icon_changed();
    }
    Ok(changed)
}

/// The picture of a variant for the chooser in Settings, drawn in the colours of the theme now.
pub fn preview(variant: &Variant) -> gio::BytesIcon {
    gio::BytesIcon::new(&glib::Bytes::from_owned(variant.app_svg(&colors()).into_bytes()))
}

/// The same with the amber dot, as the tray shows it while something needs the user.
pub fn preview_attention(variant: &Variant) -> gio::BytesIcon {
    gio::BytesIcon::new(&glib::Bytes::from_owned(variant.attention_svg(&colors()).into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon_variants::ALL;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("git-atlas-icons-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn colors() -> Colors {
        Colors::tokyo_night()
    }

    #[test]
    fn a_variant_is_written_whole_once_and_not_again_while_it_is_the_same() {
        let dir = scratch("once");
        let gnome = by_id("gnome");
        assert!(write(&dir, gnome, &colors()).unwrap());
        assert_eq!(fs::read_to_string(dir.join(APP)).unwrap(), gnome.app_svg(&colors()));
        assert_eq!(fs::read_to_string(dir.join(ATTENTION)).unwrap(), gnome.attention_svg(&colors()));
        assert!(!write(&dir, gnome, &colors()).unwrap(), "nothing to do the second time");
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "no staging file is left: {names:?}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_default_creates_nothing_but_puts_the_original_back_over_an_earlier_choice() {
        let dir = scratch("default");
        let default = by_id(DEFAULT);
        assert!(!write(&dir, default, &colors()).unwrap(), "a system that ships the icon needs no copy");
        assert!(!dir.exists());
        write(&dir, by_id("mono"), &colors()).unwrap();
        assert!(write(&dir, default, &colors()).unwrap());
        assert_eq!(fs::read_to_string(dir.join(APP)).unwrap(), default.app_svg(&colors()));
        assert_eq!(fs::read_to_string(dir.join(ATTENTION)).unwrap(), default.attention_svg(&colors()));
        assert!(!write(&dir, default, &colors()).unwrap());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_omarchy_picture_is_written_again_when_the_theme_colours_change() {
        let dir = scratch("theme");
        let omarchy = by_id("omarchy");
        assert!(write(&dir, omarchy, &colors()).unwrap());
        let other =
            Colors { bg: "#000000".into(), fg: "#ffffff".into(), accent: "#ff0000".into(), second: "#00ff00".into() };
        assert!(write(&dir, omarchy, &other).unwrap());
        assert!(fs::read_to_string(dir.join(APP)).unwrap().contains("#ff0000"));
        assert!(!write(&dir, omarchy, &other).unwrap());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_written_is_an_error_and_not_a_panic() {
        let dir = scratch("refused");
        fs::create_dir_all(&dir).unwrap();
        // A file where the folder should be.
        let blocked = dir.join("apps");
        fs::write(&blocked, "not a folder").unwrap();
        assert!(write(&blocked, by_id("gnome"), &colors()).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_variant_has_a_name_and_a_line_about_it() {
        for variant in &ALL {
            assert!(
                !variant.name.is_empty() && !variant.about.is_empty() && !variant.about.ends_with('.'),
                "{}",
                variant.id
            );
        }
    }
}
