//! An app that was replaced on disk while it ran. An install (this repository's script, a package manager) puts a new file where the old
//! one was, and the old process goes on with the old code: its windows, its tray icon and the feed the widgets read are all the old
//! version's. Linux says so: the link `/proc/self/exe` then ends with " (deleted)". With no window open the app starts again by itself;
//! with a window it says so at the top of each window and waits for the user.

use std::cell::{Cell, RefCell};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use adw::prelude::*;
use gtk::glib;

use crate::i18n::tr;
use crate::open::Ctx;
use crate::poll::TICK_SECONDS;

/// What a replaced binary leaves in `/proc/self/exe`.
const DELETED: &str = " (deleted)";
/// Nothing is looked at for this long after a start, so a binary that is replaced in a loop cannot make the app start again at once.
const SETTLE_SECONDS: i64 = 30;

/// The file that now stands where the running binary was, when the running one has been replaced.
pub fn replacement(link: &Path) -> Option<PathBuf> {
    let target = std::fs::read_link(link).ok()?;
    let path = PathBuf::from(target.to_str()?.strip_suffix(DELETED)?);
    let file = std::fs::metadata(&path).ok()?;
    (file.is_file() && std::os::unix::fs::PermissionsExt::mode(&file.permissions()) & 0o111 != 0).then_some(path)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    /// No window to disturb: start again now.
    Restart,
    /// Windows are open: tell the user, and wait.
    Offer,
}

pub fn step(replaced: bool, windows: usize) -> Step {
    match (replaced, windows) {
        (false, _) => Step::Nothing,
        (true, 0) => Step::Restart,
        (true, _) => Step::Offer,
    }
}

/// The command that waits for the old process to be gone and then runs the new binary: asked at once it would find the old one still
/// owning the application's name on the bus, hand its start over to it and end. It waits ten seconds at most.
fn relaunch(pid: u32, exe: &Path, background: bool) -> Command {
    let mut command = Command::new("/bin/sh");
    command.arg("-c").arg(r#"n=0; while kill -0 "$1" 2>/dev/null && [ "$n" -lt 100 ]; do sleep 0.1; n=$((n+1)); done; shift; exec "$@""#).arg("sh");
    command.arg(pid.to_string()).arg(exe);
    if background {
        command.arg("--background");
    }
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    command
}

thread_local! {
    static BANNERS: RefCell<Vec<glib::WeakRef<adw::Banner>>> = const { RefCell::new(Vec::new()) };
    static OFFERED: Cell<bool> = const { Cell::new(false) };
}

/// The banner at the top of a window. It stays hidden until the app has found out that it was replaced.
pub fn banner() -> adw::Banner {
    let banner = adw::Banner::builder()
        .title(tr("Git Atlas was updated. Restart to use the new version."))
        .button_label(tr("Restart"))
        .action_name("app.restart")
        .revealed(OFFERED.get())
        .build();
    BANNERS.with(|all| {
        let mut all = all.borrow_mut();
        all.retain(|banner| banner.upgrade().is_some());
        all.push(banner.downgrade());
    });
    banner
}

fn offer() {
    if !OFFERED.replace(true) {
        BANNERS.with(|all| {
            all.borrow().iter().filter_map(|banner| banner.upgrade()).for_each(|banner| banner.set_revealed(true))
        });
    }
}

/// Starts the new binary when the old process is gone, and ends this one. The windows that are open come back, as after any quit.
pub fn restart(ctx: &Ctx, exe: &Path) {
    let background = ctx.app.windows().is_empty();
    match relaunch(std::process::id(), exe, background).spawn() {
        Ok(_) => ctx.session.quit(&ctx.app),
        Err(error) => eprintln!("git-atlas: could not start the new version ({error}); it starts at the next launch"),
    }
}

/// The program that runs now, replaced or not: the file that stands in its place after an install, else the one it was started from.
fn running_exe() -> Option<PathBuf> {
    let link = Path::new("/proc/self/exe");
    replacement(link)
        .or_else(|| std::fs::read_link(link).ok().filter(|path| !path.to_string_lossy().ends_with(DELETED)))
}

/// The actions `app.restart`, for the banner's button and for the install script and the shell to call, and `app.restart-now`, for a
/// setting that is read at the start (the language) and so needs the program to start again, replaced or not.
pub fn register(ctx: &Ctx) {
    let restart_now = gtk::gio::ActionEntry::builder("restart")
        .activate({
            let ctx = ctx.clone();
            move |_: &adw::Application, _, _| match replacement(Path::new("/proc/self/exe")) {
                Some(exe) => restart(&ctx, &exe),
                None => eprintln!("git-atlas: this is already the installed version"),
            }
        })
        .build();
    let again = gtk::gio::ActionEntry::builder("restart-now")
        .activate({
            let ctx = ctx.clone();
            move |_: &adw::Application, _, _| match running_exe() {
                Some(exe) => restart(&ctx, &exe),
                None => eprintln!("git-atlas: the program that runs is gone, so it cannot start again by itself"),
            }
        })
        .build();
    ctx.app.add_action_entries([restart_now, again]);
}

/// Looks every few seconds, from half a minute after the start. A debug build looks only when asked to, so that a rebuild never
/// restarts a test or a development run by itself.
pub fn watch(ctx: &Ctx) {
    #[cfg(debug_assertions)]
    if std::env::var_os("GIT_ATLAS_WATCH_EXE").is_none() {
        return;
    }
    let started = crate::poll::now_secs();
    let ctx = ctx.clone();
    glib::timeout_add_seconds_local(TICK_SECONDS, move || {
        if crate::poll::now_secs() - started < SETTLE_SECONDS {
            return glib::ControlFlow::Continue;
        }
        let found = replacement(Path::new("/proc/self/exe"));
        match step(found.is_some(), ctx.app.windows().len()) {
            Step::Nothing => {}
            Step::Offer => offer(),
            Step::Restart => {
                if let Some(exe) = found {
                    restart(&ctx, &exe);
                }
                return glib::ControlFlow::Break;
            }
        }
        glib::ControlFlow::Continue
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("atlas-restart-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder to test in");
        folder
    }

    fn program(path: &Path, mode: u32) {
        std::fs::write(path, "#!/bin/sh\n").expect("written");
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("mode");
    }

    #[test]
    fn a_binary_is_replaced_when_the_link_ends_in_deleted_and_a_program_stands_at_the_path() {
        let dir = folder("replaced");
        let exe = dir.join("git-atlas");
        let link = dir.join("link");

        symlink(&exe, &link).expect("link");
        program(&exe, 0o755);
        assert_eq!(replacement(&link), None, "the same file is still there: nothing was replaced");

        std::fs::remove_file(&link).expect("removed");
        symlink(format!("{}{DELETED}", exe.display()), &link).expect("link");
        assert_eq!(replacement(&link), Some(exe.clone()));

        program(&exe, 0o644);
        assert_eq!(replacement(&link), None, "a file that cannot run is not a replacement");
        std::fs::remove_file(&exe).expect("removed");
        assert_eq!(replacement(&link), None, "removed, not replaced: an uninstall must not start anything");
        assert_eq!(replacement(&dir.join("no-such-link")), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_name_that_only_looks_deleted_in_the_middle_is_not_taken_for_it() {
        let dir = folder("middle");
        let link = dir.join("link");
        let odd = dir.join("git-atlas (deleted) x");
        program(&odd, 0o755);
        symlink(&odd, &link).expect("link");
        assert_eq!(replacement(&link), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_replaced_app_starts_again_only_when_no_window_is_open_and_otherwise_offers() {
        assert_eq!(step(false, 0), Step::Nothing);
        assert_eq!(step(false, 3), Step::Nothing);
        assert_eq!(step(true, 0), Step::Restart);
        assert_eq!(step(true, 1), Step::Offer);
        assert_eq!(step(true, 4), Step::Offer);
    }

    #[test]
    fn the_new_start_waits_for_the_old_process_and_keeps_its_mode() {
        let command = relaunch(4242, Path::new("/home/u/.local/bin/git-atlas"), true);
        let args: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
        assert_eq!(command.get_program(), "/bin/sh");
        assert_eq!(&args[2..], ["sh", "4242", "/home/u/.local/bin/git-atlas", "--background"]);
        let with_windows = relaunch(4242, Path::new("/x/git-atlas"), false);
        assert_eq!(with_windows.get_args().last().expect("arguments"), "/x/git-atlas");
    }

    #[test]
    fn the_wait_runs_the_program_at_once_when_the_process_is_already_gone() {
        let dir = folder("wait");
        let marker = dir.join("ran");
        let script = dir.join("git-atlas");
        std::fs::write(&script, format!("#!/bin/sh\necho \"$@\" > {}\n", marker.display())).expect("written");
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).expect("mode");

        // A process that has already ended: the program runs at once, with the flag.
        let gone = Command::new("true")
            .spawn()
            .and_then(|mut child| child.wait().map(|_| child.id()))
            .expect("a finished child");
        relaunch(gone, &script, true).status().expect("ran");
        assert_eq!(std::fs::read_to_string(&marker).expect("the program ran").trim(), "--background");
        let _ = std::fs::remove_dir_all(dir);
    }
}
