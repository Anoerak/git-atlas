//! "About Git Atlas" in the main menu: the version and the links, and on its Troubleshooting page the facts of this build and of this
//! system, the very text a bug report holds, to copy or to save.

use adw::prelude::*;
use atlas_github::bug_report::System;

use crate::bug_report::system;
use crate::i18n::{tr, tr_f};

/// The repository, which is also the home of the program.
const HOME: &str = env!("CARGO_PKG_HOMEPAGE");

/// "1.0.0", or "1.0.0 (build 102)" for a package.
fn version_text(system: &System) -> String {
    match system.build {
        Some(build) => tr_f!("{version} (build {build})", version = system.version, build = build),
        None => system.version.clone(),
    }
}

pub fn present(parent: &impl IsA<gtk::Widget>) {
    let facts = system::read();
    let dialog = adw::AboutDialog::builder()
        .application_name("Git Atlas")
        .application_icon(crate::APP_ID)
        .developer_name(env!("CARGO_PKG_AUTHORS"))
        .version(version_text(&facts))
        .website(HOME)
        .issue_url(format!("{HOME}/issues"))
        .license_type(gtk::License::MitX11)
        .copyright(format!("© 2026 {}", env!("CARGO_PKG_AUTHORS")))
        .debug_info(facts.lines())
        .debug_info_filename("git-atlas-about.txt")
        .build();
    dialog.add_link(&tr("Releases"), &format!("{HOME}/releases"));
    dialog.present(Some(parent));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_names_the_build_only_when_there_is_one() {
        let system = |build| System { version: "1.0.0".into(), build, ..System::default() };
        assert_eq!(version_text(&system(None)), "1.0.0");
        assert_eq!(version_text(&system(Some(102))), "1.0.0 (build 102)");
    }

    #[test]
    fn the_home_is_the_repository_on_github() {
        assert_eq!(HOME, "https://github.com/Anoerak/git-atlas");
    }
}
