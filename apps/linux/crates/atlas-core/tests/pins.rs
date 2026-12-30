use atlas_core::graph_filter::BranchFilter;
use atlas_core::pins::{Pin, is_branch_visible, setting_pin, toggling_branch};

fn hashes(pins: &[Pin]) -> Vec<&str> {
    pins.iter().map(|pin| pin.hash.as_str()).collect()
}

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn the_newest_pin_comes_first() {
    let mut pins = setting_pin(&[], "a", "A", Some(""), 1_000.0);
    pins = setting_pin(&pins, "b", "B", Some("later"), 2_000.0);
    assert_eq!(hashes(&pins), ["b", "a"]);
    assert_eq!(pins[0].note, "later");
    assert_eq!(pins[0].subject, "B");
}

#[test]
fn two_pins_in_one_millisecond_keep_their_order() {
    let mut pins = setting_pin(&[], "a", "A", Some(""), 5_000.0);
    pins = setting_pin(&pins, "b", "B", Some(""), 5_000.0);
    assert_eq!(hashes(&pins), ["b", "a"]);
    assert!(pins[0].time > pins[1].time);
}

#[test]
fn a_clock_that_went_back_still_puts_the_new_pin_first() {
    let mut pins = setting_pin(&[], "a", "A", Some(""), 5_000.0);
    pins = setting_pin(&pins, "b", "B", Some(""), 1_000.0);
    assert_eq!(hashes(&pins), ["b", "a"]);
}

#[test]
fn editing_a_note_keeps_the_pin_where_it_was() {
    let mut pins = setting_pin(&[], "a", "A", Some(""), 1_000.0);
    pins = setting_pin(&pins, "b", "B", Some(""), 2_000.0);
    pins = setting_pin(&pins, "a", "A", Some("why"), 9_000.0);
    assert_eq!(hashes(&pins), ["b", "a"]);
    assert_eq!(pins[1].note, "why");
    assert_eq!(pins[1].time, 1_000.0);
}

#[test]
fn no_note_removes_the_pin_and_an_unknown_hash_changes_nothing() {
    let mut pins = setting_pin(&[], "a", "A", Some(""), 1_000.0);
    pins = setting_pin(&pins, "b", "B", Some(""), 2_000.0);
    pins = setting_pin(&pins, "b", "B", None, 3_000.0);
    assert_eq!(hashes(&pins), ["a"]);
    assert_eq!(setting_pin(&pins, "zzz", "", None, 4_000.0), pins);
}

const ALL: [&str; 3] = ["main", "dev", "origin/main"];

#[test]
fn hiding_one_branch_keeps_the_others() {
    assert_eq!(
        toggling_branch(&BranchFilter::All, "dev", &names(&ALL)),
        BranchFilter::Only(names(&["main", "origin/main"]))
    );
}

#[test]
fn showing_the_last_hidden_branch_goes_back_to_all() {
    assert_eq!(
        toggling_branch(&BranchFilter::Only(names(&["main", "origin/main"])), "dev", &names(&ALL)),
        BranchFilter::All
    );
}

#[test]
fn hiding_every_branch_leaves_an_empty_list() {
    let mut filter = BranchFilter::All;
    for name in ALL {
        filter = toggling_branch(&filter, name, &names(&ALL));
    }
    assert_eq!(filter, BranchFilter::Only(Vec::new()));
    assert!(!is_branch_visible(&filter, "main"));
}

#[test]
fn the_order_of_the_list_is_the_order_of_the_branches() {
    // Showing "dev" again when "main" is hidden gives the list in the order the branches have, not the order of the clicks.
    let filter = BranchFilter::Only(names(&["origin/main"]));
    assert_eq!(toggling_branch(&filter, "dev", &names(&ALL)), BranchFilter::Only(names(&["dev", "origin/main"])));
}

#[test]
fn a_name_that_is_not_a_branch_changes_nothing() {
    assert_eq!(toggling_branch(&BranchFilter::All, "nope", &names(&ALL)), BranchFilter::All);
    let some = BranchFilter::Only(names(&["main"]));
    assert_eq!(toggling_branch(&some, "nope", &names(&ALL)), some);
}

#[test]
fn visibility_follows_the_list() {
    assert!(is_branch_visible(&BranchFilter::All, "anything"));
    assert!(is_branch_visible(&BranchFilter::Only(names(&["dev"])), "dev"));
    assert!(!is_branch_visible(&BranchFilter::Only(names(&["dev"])), "main"));
}

fn pin(hash: &str, subject: &str, note: &str, time: f64) -> Pin {
    Pin { hash: hash.into(), subject: subject.into(), note: note.into(), time }
}

#[test]
fn the_file_gives_back_what_was_written_with_the_odd_characters_of_a_note() {
    let mut all = std::collections::BTreeMap::new();
    all.insert(
        "/home/a/one".to_string(),
        vec![pin("bbb", "Fix the \\ path", "line one\nline two\twith a tab\r\n", 2_000.0), pin("aaa", "", "", 1_000.5)],
    );
    all.insert(
        "/home/a/two words".to_string(),
        vec![pin("ccc", "Subject", "ends with a backslash \\", 1_700_000_000_123.0)],
    );
    let text = atlas_core::pins::encode_pins(&all);
    assert_eq!(text.lines().count(), 5, "one line for each repository and each pin, whatever the notes hold");
    assert_eq!(atlas_core::pins::decode_pins(&text), all);
}

#[test]
fn a_repository_without_pins_is_not_written() {
    let mut all = std::collections::BTreeMap::new();
    all.insert("/home/a/one".to_string(), Vec::new());
    assert_eq!(atlas_core::pins::encode_pins(&all), "");
}

#[test]
fn lines_that_are_not_understood_are_skipped_and_the_pins_come_back_newest_first() {
    let text = "pin\t1\torphan\tS\tN\n\
                garbage\n\
                repo\t/r\n\
                pin\t1000\told\tOld\tn\n\
                pin\tsoon\tbad\tBad time\tn\n\
                pin\t1\t\tNo hash\tn\n\
                pin\t3000\tnew\tNew\t\n\
                pin\t2000\tmid\tMid\tn\textra field\n\
                pin\t3000\tnew\tAgain\tduplicate\n";
    let all = atlas_core::pins::decode_pins(text);
    assert_eq!(all.len(), 1);
    assert_eq!(hashes(&all["/r"]), ["new", "old"]);
    assert_eq!(all["/r"][0].subject, "New", "the first line of a hash is kept");
}

#[test]
fn an_empty_or_missing_file_has_no_pins() {
    assert!(atlas_core::pins::decode_pins("").is_empty());
    assert!(atlas_core::pins::decode_pins("repo\t/r\n").is_empty());
}

fn scratch(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("atlas-pins-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

#[test]
fn the_pins_of_one_repository_are_kept_apart_from_the_others_in_one_file() {
    use atlas_core::pins::{read_pins, write_pins};
    let folder = scratch("file");
    let file = folder.join("git-atlas").join("pins");
    assert!(read_pins(&file, "/a").is_empty(), "no file, no pins");
    write_pins(&file, "/a", &[pin("1", "One", "first", 10.0)]).unwrap();
    write_pins(&file, "/b", &[pin("2", "Two", "second", 20.0), pin("3", "Three", "", 5.0)]).unwrap();
    assert_eq!(read_pins(&file, "/a"), [pin("1", "One", "first", 10.0)]);
    assert_eq!(hashes(&read_pins(&file, "/b")), ["2", "3"]);
    write_pins(&file, "/a", &[]).unwrap();
    assert!(read_pins(&file, "/a").is_empty());
    assert_eq!(read_pins(&file, "/b").len(), 2, "the other repository keeps its pins");
    assert!(
        !std::fs::read_to_string(&file).unwrap().contains("/a"),
        "a repository with no pin leaves nothing in the file"
    );
    assert!(!folder.join("git-atlas").join("pins.new").exists(), "the temporary file is gone");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_file_that_is_not_ours_gives_no_pins_and_is_replaced_by_the_next_write() {
    use atlas_core::pins::{read_pins, write_pins};
    let folder = scratch("garbage");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("pins");
    std::fs::write(&file, b"\xff\xfe not a pins file\n\x00").unwrap();
    assert!(read_pins(&file, "/a").is_empty());
    write_pins(&file, "/a", &[pin("1", "One", "", 1.0)]).unwrap();
    assert_eq!(hashes(&read_pins(&file, "/a")), ["1"]);
    assert!(!std::fs::read_to_string(&file).unwrap().contains("not a pins file"));
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_write_that_cannot_be_made_says_so_and_leaves_the_old_file() {
    use atlas_core::pins::{read_pins, write_pins};
    let folder = scratch("blocked");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("pins");
    write_pins(&file, "/a", &[pin("1", "One", "", 1.0)]).unwrap();
    // A folder where the temporary file goes makes the write fail.
    std::fs::create_dir_all(folder.join("pins.new")).unwrap();
    assert!(write_pins(&file, "/a", &[pin("2", "Two", "", 2.0)]).is_err());
    assert_eq!(hashes(&read_pins(&file, "/a")), ["1"]);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_picked_branch_that_is_gone_leaves_the_list_and_all_gone_means_all_again() {
    use atlas_core::pins::pruning_branches;
    let all = names(&["main", "dev"]);
    assert_eq!(pruning_branches(&BranchFilter::All, &all), BranchFilter::All);
    assert_eq!(
        pruning_branches(&BranchFilter::Only(names(&["main", "old"])), &all),
        BranchFilter::Only(names(&["main"]))
    );
    assert_eq!(pruning_branches(&BranchFilter::Only(names(&["old"])), &all), BranchFilter::All);
    assert_eq!(
        pruning_branches(&BranchFilter::Only(Vec::new()), &all),
        BranchFilter::Only(Vec::new()),
        "hiding every branch was asked for"
    );
    assert_eq!(
        pruning_branches(&BranchFilter::Only(names(&["dev", "main"])), &all),
        BranchFilter::Only(names(&["dev", "main"])),
        "the order is kept"
    );
}
