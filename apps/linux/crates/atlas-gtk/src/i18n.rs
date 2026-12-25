//! Text the window shows in the language of the system: gettext through GLib, with one catalog per language.
//!
//! The language is the system's, as for any GTK program: `LANGUAGE`, then `LC_ALL`, `LC_MESSAGES` and `LANG`, and only for a locale
//! that is generated on the machine. A language without a catalog, and a text that is not in one, show the English text itself.
//! `tools/i18n.sh` extracts the texts from the calls below and builds the catalogs.

use std::ffi::{CString, c_char, c_ulong};
use gtk::glib;
use std::path::{Path, PathBuf};

pub const DOMAIN: &str = "git-atlas";

unsafe extern "C" {
    fn bindtextdomain(domain: *const c_char, dir: *const c_char) -> *mut c_char;
    fn bind_textdomain_codeset(domain: *const c_char, codeset: *const c_char) -> *mut c_char;
}

/// Says where the catalogs are and in which encoding to hand them out. Called first in `main`, before any text is looked up.
pub fn init() {
    // The process starts in the C locale, which ignores every catalog.
    unsafe { libc::setlocale(libc::LC_MESSAGES, c"".as_ptr()) };
    let domain = CString::new(DOMAIN).expect("no nul in the domain");
    if let Some(dir) = locale_dir().and_then(|dir| CString::new(dir.into_os_string().into_encoded_bytes()).ok()) {
        unsafe { bindtextdomain(domain.as_ptr(), dir.as_ptr()) };
    }
    unsafe { bind_textdomain_codeset(domain.as_ptr(), c"UTF-8".as_ptr()) };
}

/// Where the catalogs are: `share/locale` beside the folder of the binary (`/usr/bin` and `/usr/share`, or `~/.local/bin` and
/// `~/.local/share`), else `locale` in the data folder of the user, as the installer puts them when `XDG_DATA_HOME` is somewhere else;
/// none when neither exists, and the system's own folder is used. A debug build also takes `GIT_ATLAS_LOCALE_DIR`, to try a catalog
/// before it is installed.
fn locale_dir() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("GIT_ATLAS_LOCALE_DIR") {
        return Some(dir.into());
    }
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    first_catalog_dir(std::env::current_exe().ok().as_deref(), data.as_deref())
}

fn first_catalog_dir(exe: Option<&Path>, data: Option<&Path>) -> Option<PathBuf> {
    let beside = exe.and_then(|exe| Some(exe.parent()?.parent()?.join("share/locale")));
    let per_user = data.map(|data| data.join("locale"));
    [beside, per_user].into_iter().flatten().find(|dir| dir.is_dir())
}

/// A text of the window, in the language of the system.
pub fn tr(msgid: &str) -> String {
    // The translation of "" is the header of the catalog.
    if msgid.is_empty() { String::new() } else { glib::dgettext(Some(DOMAIN), msgid).to_string() }
}

/// The same word in two places can need two translations: the context tells them apart.
pub fn trc(context: &str, msgid: &str) -> String {
    glib::dpgettext2(Some(DOMAIN), context, msgid).to_string()
}

/// The form of a text that goes with `n`, as the language counts: Russian has three, Japanese one.
pub fn tr_n(singular: &str, plural: &str, n: u64) -> String {
    glib::dngettext(Some(DOMAIN), singular, plural, n as c_ulong).to_string()
}

/// Marks a text that is kept in a table and translated where it is shown (`tr(entry)`), so that the extraction finds it.
#[allow(unused_imports)]
pub use atlas_core::text::n_;

/// Puts the values where `{name}` stands in a text. Other braces stay as they are. A translation may move a name, never drop or invent one
/// (`msgfmt --check-format` refuses that).
pub fn fill(text: String, values: &[(&str, String)]) -> String {
    if values.is_empty() || !text.contains('{') {
        return text;
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text.as_str();
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}').and_then(|end| values.iter().find(|(name, _)| *name == &after[..end]).map(|(_, value)| (end, value))) {
            Some((end, value)) => {
                out.push_str(value);
                rest = &after[end + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A text with named values: `tr_f!("Merge {branch} into {base}", branch = a, base = b)`.
macro_rules! tr_f {
    ($msgid:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::i18n::fill($crate::i18n::tr($msgid), &[$((stringify!($name), $value.to_string())),*])
    };
}

/// A text that counts: `tr_nf!("{count} commit", "{count} commits", n)`; `{count}` is `n`, other names as in `tr_f!`.
macro_rules! tr_nf {
    ($one:literal, $other:literal, $n:expr $(, $name:ident = $value:expr)* $(,)?) => {{
        let n = $n as u64;
        $crate::i18n::fill($crate::i18n::tr_n($one, $other, n), &[("count", n.to_string()) $(, (stringify!($name), $value.to_string()))*])
    }};
}

pub(crate) use {tr_f, tr_nf};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_without_a_catalog_is_itself() {
        assert_eq!(tr("Fetch"), "Fetch");
        assert_eq!(trc("menu", "Open"), "Open");
        assert_eq!(tr_n("{count} file", "{count} files", 1), "{count} file");
        assert_eq!(tr_n("{count} file", "{count} files", 2), "{count} files");
        assert_eq!(tr(""), "");
    }

    #[test]
    fn names_are_filled_in_any_order_and_other_braces_stay() {
        let values = [("branch", "main".to_string()), ("base", "dev".to_string())];
        assert_eq!(fill("Merge {branch} into {base}".into(), &values), "Merge main into dev");
        assert_eq!(fill("Into {base} from {branch}, {base} twice".into(), &values), "Into dev from main, dev twice");
        assert_eq!(fill("{unknown} and { and } and {branch".into(), &values), "{unknown} and { and } and {branch");
        assert_eq!(fill("nothing here".into(), &values), "nothing here");
        assert_eq!(fill("{branch}".into(), &[("branch", "{base}".to_string())]), "{base}", "a value is not read again");
    }

    #[test]
    fn the_macros_fill_names_and_the_count() {
        let branch = "feature/x";
        assert_eq!(tr_f!("Merge {branch} into {base}", branch = branch, base = 3), "Merge feature/x into 3");
        assert_eq!(tr_nf!("{count} commit ahead of {branch}", "{count} commits ahead of {branch}", 1, branch = branch), "1 commit ahead of feature/x");
        assert_eq!(tr_nf!("{count} commit ahead of {branch}", "{count} commits ahead of {branch}", 5usize, branch = branch), "5 commits ahead of feature/x");
        assert_eq!(tr_f!("Plain"), "Plain");
    }

    #[test]
    fn the_catalogs_are_beside_the_binary_or_in_the_data_folder_of_the_user() {
        let root = std::env::temp_dir().join(format!("git-atlas-i18n-{}", std::process::id()));
        let (beside, data) = (root.join("prefix"), root.join("data"));
        std::fs::create_dir_all(beside.join("bin")).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        let exe = beside.join("bin/git-atlas");
        assert_eq!(first_catalog_dir(Some(&exe), Some(&data)), None, "neither folder exists: the system's own is used");
        std::fs::create_dir_all(data.join("locale")).unwrap();
        assert_eq!(first_catalog_dir(Some(&exe), Some(&data)), Some(data.join("locale")));
        std::fs::create_dir_all(beside.join("share/locale")).unwrap();
        assert_eq!(first_catalog_dir(Some(&exe), Some(&data)), Some(beside.join("share/locale")), "beside the binary comes first");
        assert_eq!(first_catalog_dir(None, None), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_table_entry_marked_with_n_is_unchanged() {
        const ENTRIES: [&str; 2] = [n_("Fetch"), n_("Pull")];
        assert_eq!(ENTRIES.map(tr), ["Fetch", "Pull"]);
    }
}
