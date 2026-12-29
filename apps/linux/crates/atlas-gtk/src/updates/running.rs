//! What runs now and where: the version and build number the program was made with, and the system a package has to fit.

use std::path::Path;

use atlas_github::updates::{Platform, Running};

/// The build number is the one the package was made with (`GIT_ATLAS_BUILD`, set by the packaging scripts); a program built by hand has
/// none, and is told only of a newer version.
pub fn running() -> Running {
    Running {
        version: env!("CARGO_PKG_VERSION").to_string(),
        build: option_env!("GIT_ATLAS_BUILD").and_then(|text| text.parse().ok()),
    }
}

/// "git-atlas 0.1.0" or, for a package, "git-atlas 0.1.0 (build 102)".
pub fn version_line(running: &Running) -> String {
    match running.build {
        Some(build) => format!("git-atlas {} (build {build})", running.version),
        None => format!("git-atlas {}", running.version),
    }
}

pub fn platform() -> Option<Platform> {
    Platform::read(&std::fs::read_to_string("/etc/os-release").ok()?, std::env::consts::ARCH)
}

/// A system that updates as one image (Bazzite, Silverblue, Kinoite): the file `ostree-booted` says so.
pub fn image_based() -> bool {
    Path::new("/run/ostree-booted").exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_running_version_is_the_one_of_the_crate_and_a_build_number_is_digits_only() {
        assert_eq!(running().version, env!("CARGO_PKG_VERSION"));
        assert!(running().build.is_none_or(|build| build.to_string().chars().all(|c| c.is_ascii_digit())));
    }

    #[test]
    fn the_version_line_names_the_build_only_when_there_is_one() {
        let line = |build| version_line(&Running { version: "0.1.0".into(), build });
        assert_eq!(line(None), "git-atlas 0.1.0");
        assert_eq!(line(Some(102)), "git-atlas 0.1.0 (build 102)");
    }
}
