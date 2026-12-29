//! What the updates keep on disk, in the cache folder: the last list of releases with its ETag, the time of the last check and the
//! downloaded package. A package is written to a part file and renamed, so that nothing reads half of it.

use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use atlas_github::updates::{Releases, parse_package_name};
use gtk::glib;

const RELEASES: &str = "releases.txt";
const CHECKED: &str = "checked";

pub fn dir() -> PathBuf {
    glib::user_cache_dir().join("git-atlas").join("updates")
}

/// The SHA-256 of the bytes in lower case hex, as GitHub writes it after `sha256:`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    glib::compute_checksum_for_data(glib::ChecksumType::Sha256, bytes).map(|text| text.to_string()).unwrap_or_default()
}

fn make_dir(dir: &Path) -> io::Result<()> {
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)
}

fn write_whole(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    let part = path.with_extension("part");
    let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(mode).open(&part)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    std::fs::rename(&part, path)
}

/// Writes the package under its own name, which must be the name of a package of ours (so it has no folder in it), and removes the
/// older ones.
pub fn save_package(dir: &Path, file: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    if parse_package_name(file).is_none() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not the name of a package"));
    }
    make_dir(dir)?;
    let target = dir.join(file);
    write_whole(&target, bytes, 0o644)?;
    for entry in std::fs::read_dir(dir)?.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name != file && parse_package_name(&name).is_some() {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    Ok(target)
}

pub fn read_releases(dir: &Path) -> Option<Releases> {
    Releases::from_text(&std::fs::read_to_string(dir.join(RELEASES)).ok()?)
}

pub fn write_releases(dir: &Path, releases: &Releases) -> io::Result<()> {
    make_dir(dir)?;
    write_whole(&dir.join(RELEASES), releases.to_text().as_bytes(), 0o600)
}

pub fn read_checked(dir: &Path) -> i64 {
    std::fs::read_to_string(dir.join(CHECKED)).ok().and_then(|text| text.trim().parse().ok()).unwrap_or(0)
}

pub fn write_checked(dir: &Path, seconds: i64) -> io::Result<()> {
    make_dir(dir)?;
    write_whole(&dir.join(CHECKED), seconds.to_string().as_bytes(), 0o600)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("git-atlas-updates-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn the_checksum_is_sha256_in_lower_hex() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn a_package_is_saved_whole_under_its_name_and_the_older_ones_go() {
        let dir = scratch("save");
        let old = save_package(&dir, "git-atlas-0.1.0-1.100-aarch64.pkg.tar.zst", b"old").expect("saved");
        std::fs::write(dir.join("notes.txt"), "keep").expect("another file");
        let new = save_package(&dir, "git-atlas-0.1.0-1.101-aarch64.pkg.tar.zst", b"new bytes").expect("saved");
        assert!(!old.exists() && new.exists());
        assert_eq!(std::fs::read(&new).expect("read"), b"new bytes");
        assert!(dir.join("notes.txt").exists(), "a file that is not a package is left alone");
        assert!(
            std::fs::read_dir(&dir)
                .expect("dir")
                .flatten()
                .all(|entry| entry.path().extension().is_none_or(|e| e != "part"))
        );
        assert_eq!(std::fs::metadata(&dir).expect("dir").permissions().mode() & 0o777, 0o700);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_name_that_is_not_a_package_is_refused_before_anything_is_written() {
        let dir = scratch("refuse");
        for name in ["../x.rpm", "git-atlas-0.1.0-1.fc45.x86_64.rpm/../../y", "x", "", "git-atlas-0.1.0-1.fc45.src.rpm"]
        {
            assert!(save_package(&dir, name, b"x").is_err(), "{name}");
        }
        assert!(!dir.exists());
    }

    #[test]
    fn the_kept_list_and_the_time_of_the_last_check_come_back() {
        let dir = scratch("kept");
        assert!(read_releases(&dir).is_none());
        assert_eq!(read_checked(&dir), 0);
        let list = Releases::from_text("\"e\"\n[{\"tag_name\":\"linux-edge\"}]").expect("a list");
        write_releases(&dir, &list).expect("written");
        write_checked(&dir, 1_790_000_000).expect("written");
        assert_eq!(read_releases(&dir).map(|kept| kept.to_text()), Some(list.to_text()));
        assert_eq!(read_checked(&dir), 1_790_000_000);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
