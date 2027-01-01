//! "Open at login": a file in the user's autostart folder that starts the app without a window. The file is the setting, so it is read
//! and not remembered: a person or a tool that removes or disables the file is respected.

use std::fs;
use std::path::{Path, PathBuf};

use gtk::glib;

use crate::i18n::tr;

const FILE: &str = "dev.gitatlas.GitAtlas.desktop";
const GROUP: &str = "Desktop Entry";

pub fn folder() -> PathBuf {
    glib::user_config_dir().join("autostart")
}

/// Whether the folder holds our entry and it is not disabled the way a desktop's own settings disable one.
pub fn is_on(folder: &Path) -> bool {
    let keys = glib::KeyFile::new();
    if keys.load_from_file(folder.join(FILE), glib::KeyFileFlags::NONE).is_err() {
        return false;
    }
    let flag = |key, default| keys.boolean(GROUP, key).unwrap_or(default);
    !flag("Hidden", false) && flag("X-GNOME-Autostart-enabled", true)
}

/// Writes the entry for `exe`, or removes it. A removal of a file that is not there is not an error.
pub fn set(folder: &Path, exe: &Path, on: bool) -> Result<(), String> {
    let file = folder.join(FILE);
    if !on {
        return match fs::remove_file(&file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {error}", file.display())),
            _ => Ok(()),
        };
    }
    let text = entry(exe)?;
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    // Whole or not at all: the session manager may read the folder at any moment.
    let part = folder.join(format!(".{FILE}.part"));
    fs::write(&part, text).map_err(|error| format!("{}: {error}", part.display()))?;
    fs::rename(&part, &file).map_err(|error| format!("{}: {error}", file.display()))
}

/// The program that is running, as a login can start it. After an install over a running copy Linux reports the old file as deleted.
pub fn program() -> Result<PathBuf, String> {
    let path = std::env::current_exe().map_err(|error| error.to_string())?;
    Ok(without_deleted(path))
}

fn without_deleted(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    match text.strip_suffix(" (deleted)") {
        Some(rest) if Path::new(rest).exists() => PathBuf::from(rest),
        _ => path,
    }
}

fn entry(exe: &Path) -> Result<String, String> {
    let exe = exe
        .to_str()
        .filter(|text| !text.contains('\n'))
        .ok_or_else(|| tr("the path of the program is not plain text"))?;
    let keys = glib::KeyFile::new();
    keys.set_string(GROUP, "Type", "Application");
    keys.set_string(GROUP, "Name", "Git Atlas");
    keys.set_string(GROUP, "Comment", &tr("Starts Git Atlas without a window"));
    keys.set_string(GROUP, "Exec", &format!("{} --background", exec_arg(exe)));
    // A program that was removed leaves an entry that the session skips.
    keys.set_string(GROUP, "TryExec", exe);
    keys.set_string(GROUP, "Icon", "dev.gitatlas.GitAtlas");
    keys.set_boolean(GROUP, "Terminal", false);
    keys.set_boolean(GROUP, "StartupNotify", false);
    Ok(keys.to_data().to_string())
}

// One argument of the Exec key as the Desktop Entry specification has it: in double quotes when it holds a reserved character, with
// the quote, backtick, dollar and backslash escaped. The string escaping of the file comes on top and the key file does that.
fn exec_arg(arg: &str) -> String {
    let arg = arg.replace('%', "%%");
    if !arg.chars().any(|c| " \t\"'\\<>~|&;$*?#()`".contains(c)) {
        return arg;
    }
    let mut out = String::from("\"");
    for c in arg.chars() {
        if "\"`$\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("atlas-autostart-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    // What the session manager does with the entry: undo the string escaping of the file, then the quoting of the command.
    fn argv(folder: &Path) -> Vec<String> {
        let keys = glib::KeyFile::new();
        keys.load_from_file(folder.join(FILE), glib::KeyFileFlags::NONE).expect("a file that loads");
        let exec = keys.string(GROUP, "Exec").expect("an Exec key");
        glib::shell_parse_argv(exec.as_str())
            .expect("a command that parses")
            .iter()
            .map(|word| word.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_program_comes_back_as_it_was_given_whatever_its_path_holds() {
        let paths = [
            "/home/s/.local/bin/git-atlas",
            "/home/s/My Apps/git atlas",
            "/tmp/\"quoted\" $HOME `id` back\\slash",
            "/tmp/it's;(odd)*?#~|&<>",
        ];
        for (n, path) in paths.iter().enumerate() {
            let folder = folder(&format!("quote{n}"));
            set(&folder, Path::new(path), true).expect("written");
            assert_eq!(argv(&folder), [path.to_string(), "--background".to_string()], "{path}");
            let _ = fs::remove_dir_all(folder);
        }
    }

    #[test]
    fn a_percent_sign_is_doubled_because_the_launcher_reads_it_as_a_field_code() {
        assert_eq!(exec_arg("/opt/100%/git-atlas"), "/opt/100%%/git-atlas");
    }

    #[test]
    fn a_plain_path_is_not_quoted() {
        assert_eq!(exec_arg("/home/s/.local/bin/git-atlas"), "/home/s/.local/bin/git-atlas");
    }

    #[test]
    fn the_entry_says_what_the_session_needs_and_asks_for_no_terminal() {
        let folder = folder("entry");
        set(&folder, Path::new("/home/s/.local/bin/git-atlas"), true).expect("written");
        let text = fs::read_to_string(folder.join(FILE)).expect("a file");
        for line in [
            "[Desktop Entry]",
            "Type=Application",
            "Exec=/home/s/.local/bin/git-atlas --background",
            "TryExec=/home/s/.local/bin/git-atlas",
            "Terminal=false",
        ] {
            assert!(text.lines().any(|found| found == line), "{line} in {text}");
        }
        assert!(!text.contains("Hidden"), "{text}");
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn it_is_on_while_the_file_is_there_and_off_when_it_is_removed_or_missing() {
        let folder = folder("toggle");
        assert!(!is_on(&folder), "no folder yet");
        set(&folder, Path::new("/bin/git-atlas"), true).expect("written");
        assert!(is_on(&folder));
        set(&folder, Path::new("/bin/git-atlas"), true).expect("written again");
        assert!(is_on(&folder), "writing twice changes nothing");
        set(&folder, Path::new("/bin/git-atlas"), false).expect("removed");
        assert!(!is_on(&folder) && !folder.join(FILE).exists());
        set(&folder, Path::new("/bin/git-atlas"), false).expect("removing what is not there is fine");
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn an_entry_that_a_desktop_disabled_counts_as_off() {
        let folder = folder("hidden");
        for disabled in ["Hidden=true", "X-GNOME-Autostart-enabled=false"] {
            fs::create_dir_all(&folder).expect("a folder");
            fs::write(folder.join(FILE), format!("[Desktop Entry]\nType=Application\nExec=x\n{disabled}\n"))
                .expect("seeded");
            assert!(!is_on(&folder), "{disabled}");
        }
        fs::write(folder.join(FILE), "[Desktop Entry]\nType=Application\nExec=x\nHidden=false\n").expect("seeded");
        assert!(is_on(&folder));
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn a_folder_that_cannot_be_written_is_an_error_with_its_path_and_leaves_nothing_half_written() {
        let folder = folder("blocked");
        fs::create_dir_all(&folder).expect("a folder");
        let blocker = folder.join("autostart");
        fs::write(&blocker, "a file where the folder should be").expect("seeded");
        let error = set(&blocker, Path::new("/bin/git-atlas"), true).expect_err("refused");
        assert!(error.contains("autostart"), "{error}");
        assert!(!is_on(&blocker));
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn a_program_that_is_not_plain_text_is_refused() {
        use std::os::unix::ffi::OsStrExt;
        let odd = Path::new(std::ffi::OsStr::from_bytes(b"/bin/git-\xff-atlas"));
        assert!(entry(odd).is_err());
        assert!(entry(Path::new("/bin/git\natlas")).is_err());
    }

    #[test]
    fn the_deleted_marker_of_a_replaced_program_is_dropped_only_when_the_new_file_is_there() {
        let folder = folder("deleted");
        fs::create_dir_all(&folder).expect("a folder");
        let marked = folder.join("git-atlas (deleted)");
        assert_eq!(without_deleted(marked.clone()), marked, "nothing at the plain path yet");
        fs::write(folder.join("git-atlas"), "").expect("seeded");
        assert_eq!(without_deleted(marked), folder.join("git-atlas"));
        assert_eq!(without_deleted(folder.join("git-atlas")), folder.join("git-atlas"));
        let _ = fs::remove_dir_all(folder);
    }
}
