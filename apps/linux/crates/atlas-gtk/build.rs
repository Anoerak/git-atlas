//! Bundles the icons the system theme does not have into the binary, so that it runs from anywhere, and tells the program how it was
//! built: the Rust version, the target and the profile, which the About window names.

use std::path::PathBuf;
use std::process::Command;

/// The version number of the compiler that builds this: the second word of `rustc --version`.
fn rustc_version() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    Command::new(rustc)
        .arg("--version")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|text| text.split_whitespace().nth(1).map(str::to_string))
        .unwrap_or_default()
}

fn main() {
    println!("cargo:rerun-if-env-changed=RUSTC");
    println!("cargo:rustc-env=GIT_ATLAS_RUSTC={}", rustc_version());
    for name in ["TARGET", "PROFILE"] {
        println!("cargo:rustc-env=GIT_ATLAS_{name}={}", std::env::var(name).unwrap_or_default());
    }
    println!("cargo:rerun-if-changed=icons");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let status = Command::new("glib-compile-resources")
        .args(["--sourcedir=icons", "--target"])
        .arg(out.join("icons.gresource"))
        .arg("icons/icons.gresource.xml")
        .status()
        .expect("glib-compile-resources not found: it comes with glib2 on Arch and glib2-devel on Fedora");
    assert!(status.success(), "glib-compile-resources failed");
}
