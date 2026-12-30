// Port of watch-filter.swift: what a change at a path says about the repository.

use std::path::Path;

// What inside .git says that the repository changed. Everything else there (objects, logs, hooks, lock files, the
// editor's message file) is noise that git writes while it works, and objects alone would drown the rest.
const GIT_STATE_NAMES: [&str; 12] = [
    "HEAD",
    "index",
    "refs",
    "packed-refs",
    "config",
    "shallow",
    "FETCH_HEAD",
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "rebase-merge",
    "rebase-apply",
];

/// `git_dirs` are the git directory and, for a linked work tree, the common one that holds the refs. All paths are real paths,
/// so a folder reached through a symlink still matches.
pub fn is_relevant_change(path: &Path, git_dirs: &[&Path]) -> bool {
    if path.as_os_str().as_encoded_bytes().ends_with(b".lock") {
        return false;
    }
    for dir in git_dirs {
        if path == *dir {
            return false;
        }
        if let Ok(inside) = path.strip_prefix(dir) {
            let first = inside.components().next().and_then(|part| part.as_os_str().to_str());
            return first.is_some_and(|name| GIT_STATE_NAMES.contains(&name));
        }
    }
    // A repository inside this work tree, such as a submodule's .git, is not this repository's state.
    !path.components().any(|part| part.as_os_str() == ".git")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relevant(path: &str) -> bool {
        is_relevant_change(Path::new(path), &[Path::new("/r/.git")])
    }

    #[test]
    fn the_filter_keeps_state_and_work_tree_files_and_drops_objects_locks_and_logs() {
        for path in [
            "/r/src/a.ts",
            "/r/.git/HEAD",
            "/r/.git/index",
            "/r/.git/refs/heads/main",
            "/r/.git/rebase-merge/done",
            "/r/.git/MERGE_HEAD",
            "/r/.git/packed-refs",
        ] {
            assert!(relevant(path), "{path}");
        }
        for path in [
            "/r/.git/objects/ab/cdef",
            "/r/.git/index.lock",
            "/r/.git/refs/heads/main.lock",
            "/r/.git/logs/HEAD",
            "/r/.git/COMMIT_EDITMSG",
            "/r/.git/hooks/pre-commit",
            "/r/.git",
            "/r/vendor/lib/.git/HEAD",
            "/r/vendor/lib/.git",
        ] {
            assert!(!relevant(path), "{path}");
        }
    }

    #[test]
    fn a_folder_that_only_starts_like_the_git_folder_is_a_work_tree_folder() {
        assert!(relevant("/r/.github/workflows/ci.yml"));
        assert!(relevant("/r/.gitignore"));
        assert!(relevant("/r/.git-notes/a"));
    }

    #[test]
    fn a_linked_work_tree_has_its_state_in_two_folders() {
        let dirs = [Path::new("/main/.git/worktrees/wt"), Path::new("/main/.git")];
        assert!(is_relevant_change(Path::new("/main/.git/worktrees/wt/HEAD"), &dirs));
        assert!(is_relevant_change(Path::new("/main/.git/refs/heads/topic"), &dirs));
        assert!(is_relevant_change(Path::new("/main/.git/packed-refs"), &dirs));
        assert!(!is_relevant_change(Path::new("/main/.git/objects/ab/cd"), &dirs));
        assert!(!is_relevant_change(Path::new("/main/.git/worktrees/wt/logs/HEAD"), &dirs));
        assert!(is_relevant_change(Path::new("/wt/src/a.rs"), &dirs));
    }
}
