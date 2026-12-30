mod support;

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use atlas_core::fetch_time::read_fetched_at;
use atlas_core::{GraphFilter, read_snapshot};
use support::Repo;

fn stamp(repo: &Repo, seconds_ago: u64) -> i64 {
    let when = SystemTime::now() - Duration::from_secs(seconds_ago);
    let file = fs::File::options().create(true).append(true).open(repo.path.join(".git/FETCH_HEAD")).unwrap();
    file.set_modified(when).unwrap();
    i64::try_from(when.duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap()
}

#[test]
fn a_repository_that_never_fetched_has_no_time() {
    let repo = Repo::new();
    repo.commit("one");
    assert_eq!(read_fetched_at(&repo.git()), None);
}

#[test]
fn the_time_is_the_last_write_to_fetch_head() {
    let repo = Repo::new();
    repo.commit("one");
    let at = stamp(&repo, 600);
    assert_eq!(read_fetched_at(&repo.git()), Some(at));
    let again = stamp(&repo, 5);
    assert_eq!(read_fetched_at(&repo.git()), Some(again));
}

#[test]
fn a_real_fetch_sets_it_and_the_snapshot_carries_it() {
    let repo = support::busy();
    let snapshot = read_snapshot(&repo.git(), &GraphFilter::default(), 50).unwrap();
    let at = snapshot.status.fetched_at.expect("busy() fetches from its origin");
    let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    assert!((0..120_000).contains(&(now - at)), "fetched {} ms ago", now - at);
}

#[test]
fn a_subfolder_and_a_linked_worktree_find_their_own_file() {
    let repo = Repo::new();
    repo.commit("one");
    let at = stamp(&repo, 60);
    let sub = repo.path.join("sub");
    fs::create_dir_all(&sub).unwrap();
    assert_eq!(read_fetched_at(&atlas_core::Git::new(&sub)), Some(at));
    let linked = repo.root.join("linked");
    repo.sh(&["worktree", "add", "-q", "-b", "side", linked.to_str().unwrap()]);
    let git = support::ENV.iter().fold(atlas_core::Git::new(&linked), |git, (key, value)| git.with_env(*key, *value));
    // git keeps a FETCH_HEAD for each linked worktree, so the main one's time is not the linked one's.
    assert_eq!(read_fetched_at(&git), None);
    let path = git.probe(&["rev-parse", "--git-path", "FETCH_HEAD"]).unwrap();
    let file = fs::File::options().create(true).append(true).open(linked.join(path.trim())).unwrap();
    let when = SystemTime::now() - Duration::from_secs(30);
    file.set_modified(when).unwrap();
    let expected = i64::try_from(when.duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    assert_eq!(read_fetched_at(&git), Some(expected));
}
