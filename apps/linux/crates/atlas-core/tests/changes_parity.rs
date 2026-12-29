mod support;

use atlas_core::diff_model::DiffTarget;
use atlas_core::parse_diff::{MAX_DIFF_LINES, parse_diff};
use atlas_core::read_diff::diff_text;
use atlas_core::status::{FileChange, read_parsed_status};
use support::diff_parity::{available, collation_difference, same_diffs, same_tree};
use support::{Repo, busy};

// The text of every staged and unstaged diff of the repository, with what this crate makes of it.
fn cases(repo: &Repo, label: &str) -> Vec<(String, String, atlas_core::diff_model::FileDiff)> {
    let git = repo.git();
    let status = read_parsed_status(&git).unwrap();
    let mut out = Vec::new();
    let mut add = |kind: &str, files: &[FileChange], wrap: fn(FileChange) -> DiffTarget| {
        for file in files {
            let target = wrap(file.clone());
            let text = diff_text(&git, &target).unwrap().expect("a two sided diff");
            let diff = parse_diff(&text, &file.path, file.old_path.as_deref(), MAX_DIFF_LINES);
            out.push((format!("{label} {kind} {}", file.path), text, diff));
        }
    };
    add("staged", &status.staged, DiffTarget::Staged);
    add("unstaged", &status.changed, DiffTarget::Unstaged);
    out
}

// Code with function names for the hunk sections, text in other scripts, Windows line ends, no newline at the end, a mode change, a
// binary file, lines that look like diff markers and a file with several hundred changed lines.
fn texty() -> Repo {
    let repo = Repo::new();
    let function = |name: &str, body: &str| {
        format!("fn {name}() {{\n{}}}\n\n", (0..12).map(|n| format!("    let v{n} = {body};\n")).collect::<String>())
    };
    repo.write("code.rs", &(function("alpha", "1") + &function("beta", "2") + &function("gamma", "3")));
    repo.write("uni.txt", "caf\u{e9}\n\u{4e16}\u{754c}\n\u{1f600} emoji\nend\n");
    repo.write("crlf.txt", "a\r\nb\r\nc\r\n");
    repo.write("nonl.txt", "one\ntwo");
    repo.write("blank.txt", "a\n\nb\n\n\nc\n");
    repo.write("script.sh", "#!/bin/sh\necho hi\n");
    repo.write("markers.txt", "-- a comment\n++ plus\n@@ not a hunk @@\ndiff --git a/x b/x\nkeep\n");
    repo.write("big.txt", &(0..900).map(|n| format!("line {n}\n")).collect::<String>());
    std::fs::write(repo.path.join("bin.dat"), [0u8, 1, 2, 3]).unwrap();
    repo.sh(&["add", "-A"]);
    repo.sh(&["commit", "-q", "-m", "texty base"]);

    repo.write("code.rs", &(function("alpha", "10") + &function("beta", "2") + &function("gamma", "30")));
    repo.write("uni.txt", "caf\u{e9} noir\n\u{4e16}\u{754c}!\n\u{1f600} emoji\nend\n");
    repo.write("crlf.txt", "a\r\nB\r\nc\r\n");
    repo.write("nonl.txt", "one\ntwo\nthree");
    repo.write("blank.txt", "a\n\nB\n\n\n\nc\n");
    repo.write("markers.txt", "-- a changed comment\n++ plus\n@@ still not a hunk @@\ndiff --git a/y b/y\nkeep\n");
    repo.write(
        "big.txt",
        &(0..900)
            .map(|n| if n % 3 == 0 { format!("changed {n}\n") } else { format!("line {n}\n") })
            .collect::<String>(),
    );
    std::fs::write(repo.path.join("bin.dat"), [0u8, 9, 9, 9]).unwrap();
    repo.sh(&["update-index", "--chmod=+x", "script.sh"]);
    repo.sh(&["add", "code.rs", "uni.txt", "script.sh"]);
    repo.write("uni.txt", "caf\u{e9} noir\n\u{4e16}\u{754c}!\n\u{1f600} emoji!\nend\nmore\n");
    repo
}

#[test]
fn diffs_equal_the_extensions_hunks_and_side_by_side_rows() {
    if !available() {
        return;
    }
    let mut all = cases(&busy(), "busy");
    all.extend(cases(&texty(), "texty"));
    assert!(
        all.iter().any(|(name, ..)| name.contains("code.rs") && name.contains("staged")),
        "the fixture must have a staged code file"
    );
    assert!(all.iter().any(|(_, _, diff)| diff.hunks.iter().any(|h| !h.section.is_empty())), "a hunk with a section");
    assert!(all.iter().any(|(_, _, diff)| diff.hunks.len() > 1), "a diff with several hunks");
    assert!(all.iter().any(|(_, _, diff)| diff.binary), "a binary file");
    assert!(all.len() >= 12, "only {} diffs", all.len());
    assert_eq!(same_diffs(&all, "diffs"), all.len());
}

#[test]
fn the_folder_tree_equals_the_extensions() {
    if !available() {
        return;
    }
    assert_eq!(same_tree(), 22);
}

#[test]
fn file_names_sort_the_way_the_extension_sorts_them() {
    if !available() {
        return;
    }
    // A small generator, so the names are the same on every run.
    let alphabet: Vec<char> =
        "aAbBzZ09_-. ~+$\u{e9}\u{c9}\u{fc}\u{f1}1\u{e0}\u{e7}\u{ef}\u{f6}\u{f8}\u{fd}\u{ff}\u{e5}\u{f4}\u{f9}"
            .chars()
            .collect();
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let names: Vec<String> = (0..600)
        .map(|_| {
            let length = 1 + (next() % 7) as usize;
            (0..length).map(|_| alphabet[(next() % alphabet.len() as u64) as usize]).collect()
        })
        .collect();
    assert_eq!(collation_difference(&names), None);
}
