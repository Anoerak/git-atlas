//! Bundles the icons the system theme does not have into the binary, so that it runs from anywhere.

use std::path::PathBuf;
use std::process::Command;

fn main() {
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
