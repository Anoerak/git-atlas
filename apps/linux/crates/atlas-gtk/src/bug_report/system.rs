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

/// The commit the packaging named (`GIT_ATLAS_COMMIT`, set by the packaging scripts like the build number): only hex digits, so that
/// nothing else can get into a report through it. A program built by hand or from a source archive has none.
fn commit_of(text: Option<&str>) -> String {
    text.map(str::trim)
        .filter(|text| (7..=40).contains(&text.len()) && text.chars().all(|c| c.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
        .unwrap_or_default()
}

/// The language the system asks the window to be in, as gettext reads it: the locale is the first of `LC_ALL`, `LC_MESSAGES` and `LANG`
/// that is set, and in "C" or "POSIX" there is none (`LANGUAGE` is ignored there); otherwise the first language of `LANGUAGE` wins over the
/// locale's own. Without the encoding and modifier: "de_DE.UTF-8@euro" is "de_DE".
fn language_of(environment: impl Fn(&str) -> String) -> String {
    let name = |text: &str| text.split(['.', '@']).next().unwrap_or_default().trim().to_string();
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .map(|variable| environment(variable))
        .find(|value| !value.trim().is_empty())
        .map(|value| name(&value))
        .unwrap_or_default();
    if matches!(locale.as_str(), "" | "C" | "POSIX") {
        return String::new();
    }
    environment("LANGUAGE").split(':').map(name).find(|language| !language.is_empty()).unwrap_or(locale)
}

/// Everything but the toolkit versions: libadwaita asks for GTK to be initialised before it will say its version.
fn facts() -> System {
    let running = crate::updates::running();
    let environment = |name: &str| std::env::var(name).unwrap_or_default();
    System {
        version: running.version,
        build: running.build,
        commit: commit_of(option_env!("GIT_ATLAS_COMMIT")),
        rustc: env!("GIT_ATLAS_RUSTC").to_string(),
        target: env!("GIT_ATLAS_TARGET").to_string(),
        profile: env!("GIT_ATLAS_PROFILE").to_string(),
        language: language_of(environment),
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
    fn a_commit_is_only_hex_digits_of_a_sane_length() {
        assert_eq!(commit_of(Some("3AF339B12345\n")), "3af339b12345");
        assert_eq!(commit_of(Some("3af339b")), "3af339b");
        assert_eq!(commit_of(Some("3af339")), "");
        assert_eq!(commit_of(Some(&"a".repeat(41))), "");
        assert_eq!(commit_of(Some("abc123g")), "");
        assert_eq!(commit_of(Some("abc123d\n- Token: x")), "");
        assert_eq!(commit_of(None), "");
    }

    #[test]
    fn the_language_is_read_in_gettexts_order_without_its_encoding() {
        let with = |pairs: &'static [(&'static str, &'static str)]| {
            language_of(move |name| {
                pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string()).unwrap_or_default()
            })
        };
        assert_eq!(with(&[("LANG", "de_DE.UTF-8")]), "de_DE");
        assert_eq!(with(&[("LANGUAGE", "fr:en"), ("LANG", "de_DE.UTF-8")]), "fr");
        assert_eq!(with(&[("LC_ALL", "sv_SE.UTF-8@euro"), ("LANG", "de_DE.UTF-8")]), "sv_SE");
        assert_eq!(with(&[("LANGUAGE", "ja"), ("LANG", "de_DE.UTF-8")]), "ja");
        assert_eq!(with(&[("LANGUAGE", ""), ("LANG", "de_DE.UTF-8")]), "de_DE");
        assert_eq!(with(&[("LANGUAGE", "ja"), ("LC_ALL", "C")]), "", "LANGUAGE is ignored in the C locale");
        assert_eq!(with(&[("LANG", "C.UTF-8")]), "");
        assert_eq!(with(&[("LC_ALL", "C"), ("LANG", "de_DE.UTF-8")]), "", "the first locale that is set decides");
        assert_eq!(with(&[("LANG", "POSIX")]), "");
        assert_eq!(with(&[]), "");
    }

    #[test]
    fn the_report_names_the_version_and_the_architecture_of_this_build() {
        let system = facts();
        assert_eq!(system.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(system.arch, std::env::consts::ARCH);
        assert!(system.gtk.is_empty() && system.adwaita.is_empty(), "the toolkit is read once the window is up");
    }
}
