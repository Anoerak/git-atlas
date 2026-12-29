//! The facts about the machine that go into a report. Nothing here names the person, the computer, a folder or a repository.

use atlas_github::bug_report::System;

/// `PRETTY_NAME` of an os-release file, without its quotes.
pub fn pretty_name(os_release: &str) -> String {
    os_release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .map(|value| value.trim().trim_matches(['"', '\'']).to_string())
        .unwrap_or_default()
}

/// Everything but the toolkit versions: libadwaita asks for GTK to be initialised before it will say its version.
fn facts() -> System {
    let running = crate::updates::running();
    let environment = |name: &str| std::env::var(name).unwrap_or_default();
    System {
        version: running.version,
        build: running.build,
        arch: std::env::consts::ARCH.to_string(),
        distribution: std::fs::read_to_string("/etc/os-release").map(|text| pretty_name(&text)).unwrap_or_default(),
        desktop: environment("XDG_CURRENT_DESKTOP"),
        session: environment("XDG_SESSION_TYPE"),
        ..System::default()
    }
}

/// Called with the window up, so GTK is initialised.
pub fn read() -> System {
    System {
        gtk: format!("{}.{}.{}", gtk::major_version(), gtk::minor_version(), gtk::micro_version()),
        adwaita: format!("{}.{}.{}", adw::major_version(), adw::minor_version(), adw::micro_version()),
        ..facts()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pretty_name_is_read_with_or_without_quotes_and_is_empty_when_missing() {
        assert_eq!(pretty_name("NAME=\"Arch\"\nPRETTY_NAME=\"Arch Linux ARM\"\nID=archarm\n"), "Arch Linux ARM");
        assert_eq!(pretty_name("PRETTY_NAME='Bazzite 45'\n"), "Bazzite 45");
        assert_eq!(pretty_name("PRETTY_NAME=Plain\n"), "Plain");
        assert_eq!(pretty_name("ID=fedora\nNAME=Fedora\n"), "");
        assert_eq!(pretty_name(""), "");
    }

    #[test]
    fn the_report_names_the_version_and_the_architecture_of_this_build() {
        let system = facts();
        assert_eq!(system.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(system.arch, std::env::consts::ARCH);
        assert!(system.gtk.is_empty() && system.adwaita.is_empty(), "the toolkit is read once the window is up");
    }
}
