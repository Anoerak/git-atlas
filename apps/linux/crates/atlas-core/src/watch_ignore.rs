// What git says is ignored, so that folders nobody looks at (target, node_modules) cost no watch and make no events.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::git::Git;

/// The ignored folders below `under` (the whole work tree when None), as absolute paths. A folder that is ignored as a whole comes
/// back as itself; when `under` is inside an ignored folder, that folder comes back. None when git cannot say.
pub fn ignored_dirs(git: &Git, work: &Path, under: Option<&Path>) -> Option<HashSet<PathBuf>> {
    let mut args = vec!["ls-files", "--others", "--ignored", "--exclude-standard", "--directory", "-z"];
    let spec;
    if let Some(under) = under {
        spec = format!(":(literal){}", under.strip_prefix(work).ok()?.display());
        args.extend(["--", &spec]);
    }
    let text = git.run(&args).ok()?;
    Some(text.split('\0').filter_map(|entry| entry.strip_suffix('/')).map(|entry| work.join(entry)).collect())
}

/// Whether git ignores this path. A path git cannot judge counts as not ignored, so it is watched.
pub fn is_ignored(git: &Git, path: &Path) -> bool {
    let Some(path) = path.to_str() else { return false };
    git.run(&["check-ignore", "-q", "--", path]).is_ok()
}
