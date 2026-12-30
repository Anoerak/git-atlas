// One test in its own binary: it changes the environment of the process, which other tests must not see.
use std::path::{Path, PathBuf};
use std::process::Command;

use atlas_core::{Git, RunOptions};

// Removes the folder when the test ends, also when an assertion fails.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> Scratch {
    let dir = std::env::temp_dir().join(format!("atlas-english-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    Scratch(dir)
}

// A French locale compiled into a folder of our own, as the user's machine may have one and this one has none installed.
fn french(dir: &Path) -> bool {
    let source = Path::new("/usr/share/i18n/locales/fr_FR").is_file();
    let catalog = Path::new("/usr/share/locale/fr/LC_MESSAGES/git.mo").is_file();
    let built = source
        && catalog
        && Command::new("localedef")
            .args(["-i", "fr_FR", "-f", "UTF-8"])
            .arg(dir.join("fr_FR.UTF-8"))
            .output()
            .map(|out| dir.join("fr_FR.UTF-8").is_dir() || out.status.success())
            .unwrap_or(false);
    if !built {
        eprintln!("skipped: no fr_FR locale source or no French git catalog");
    }
    built
}

fn say(args: &[&str], cwd: &Path) -> (String, String) {
    let mut command = Command::new("git");
    atlas_core::git::without_repo_env(&mut command);
    let out = command.args(args).current_dir(cwd).output().unwrap();
    (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

// A repository that has no identity and cannot find one elsewhere: committing says so over several lines.
fn no_config() -> RunOptions {
    let env = [("GIT_CONFIG_GLOBAL", "/dev/null"), ("GIT_CONFIG_SYSTEM", "/dev/null")];
    RunOptions { env: env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..RunOptions::default() }
}

fn in_english() -> RunOptions {
    RunOptions { english: true, ..RunOptions::default() }
}

#[test]
fn git_speaks_the_users_language_unless_a_run_asks_for_english() {
    let scratch = scratch();
    let dir = scratch.0.clone();
    if !french(&dir) {
        return;
    }
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    // The test process stands for a user whose session is French. Nothing else runs in this binary.
    unsafe {
        std::env::set_var("LOCPATH", &dir);
        std::env::set_var("LC_ALL", "fr_FR.UTF-8");
    }
    say(&["init", "-q"], &repo);
    say(&["config", "user.name", "T"], &repo);
    say(&["config", "user.email", "t@example.com"], &repo);
    std::fs::write(repo.join("é ü.txt"), "x").unwrap();
    say(&["add", "."], &repo);
    say(&["commit", "-q", "-m", "café ☕ — déjà vu"], &repo);

    let git = Git::new(&repo);
    let bare = dir.join("nameless");
    std::fs::create_dir_all(&bare).unwrap();
    say(&["init", "-q"], &bare);
    let nameless = Git::new(&bare);
    for setting in [("LC_ALL", "fr_FR.UTF-8"), ("LANG", "fr_FR.UTF-8"), ("LANGUAGE", "fr")] {
        unsafe {
            if setting.0 != "LC_ALL" {
                std::env::remove_var("LC_ALL");
            }
            std::env::set_var(setting.0, setting.1);
        }
        // The test is only worth something if plain git does answer in French here.
        let (_, plain) = say(&["checkout", "nosuch"], &repo);
        assert!(plain.starts_with("erreur"), "{setting:?}: plain git said {plain:?}");

        // By default: the user's language, and the message still finds the line that says what went wrong.
        let error = git.run(&["checkout", "nosuch"]).unwrap_err();
        assert_eq!(error.stderr, plain, "{setting:?}");
        assert!(error.message().starts_with("erreur\u{a0}: "), "{setting:?}: {}", error.message());
        let missing = git.run(&["-C", "/nonexistent-atlas", "status"]).unwrap_err();
        assert!(missing.message().starts_with("fatal\u{a0}: "), "{setting:?}: {}", missing.message());
        // Hints and an explanation come first; the reason is the last line, as in English.
        let unknown = nameless
            .run_with(&["-c", "user.useConfigOnly=true", "commit", "--allow-empty", "-m", "x"], no_config())
            .unwrap_err();
        assert!(unknown.stderr.lines().count() > 3, "{setting:?}: {}", unknown.stderr);
        assert!(unknown.message().starts_with("fatal\u{a0}: "), "{setting:?}: {}", unknown.message());

        // A run that asks for English gets it.
        let error = git.run_with(&["checkout", "nosuch"], in_english()).unwrap_err();
        assert!(error.stderr.starts_with("error: pathspec 'nosuch' did not match"), "{setting:?}: {}", error.stderr);
        let missing = git.run_with(&["-C", "/nonexistent-atlas", "status"], in_english()).unwrap_err();
        assert!(missing.message().starts_with("fatal: cannot change to"), "{setting:?}: {}", missing.message());
        unsafe { std::env::set_var("LC_ALL", "fr_FR.UTF-8") };
    }

    // An English run gives the same bytes as plain git under the same environment: names, commit text, quoting, and the case
    // folding of non-ASCII text, which follows the character type of the locale (LC_ALL=C would find nothing in the last one).
    for args in [
        vec!["log", "--format=%s"],
        vec!["ls-files", "-z"],
        vec!["ls-files"],
        vec!["status", "--porcelain"],
        vec!["show", "--stat", "--format=%an %s"],
        vec!["log", "--format=%H%x00%s%x00%an"],
        vec!["log", "-i", "--grep=CAFÉ", "--format=%s"],
    ] {
        let (plain, _) = say(&args, &repo);
        assert_eq!(git.run_with(&args, in_english()).unwrap(), plain, "{args:?}");
        assert_eq!(git.run(&args).unwrap(), plain, "{args:?}");
    }
    assert_eq!(
        git.run_with(&["log", "-i", "--grep=CAFÉ", "--format=%s"], in_english()).unwrap(),
        "café ☕ — déjà vu\n"
    );
}
