//! Port of read-fetch-time.swift: when the repository last fetched. Fetch and pull both rewrite FETCH_HEAD, even when nothing arrived.

use std::time::UNIX_EPOCH;

use crate::git::Git;

/// Epoch milliseconds of the last write to FETCH_HEAD, None when it was never fetched or git cannot say where the file is.
pub fn read_fetched_at(git: &Git) -> Option<i64> {
    let path = git.probe(&["rev-parse", "--git-path", "FETCH_HEAD"])?;
    let path = path.trim();
    if path.is_empty() {
        return None;
    }
    let modified = std::fs::metadata(git.cwd().join(path)).ok()?.modified().ok()?;
    let since = modified.duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(since.as_millis()).ok()
}

/// "fetched just now", "fetched 2 min ago", "fetched 3 h ago", "fetched 4 d ago", from epoch milliseconds.
pub fn fetched_text(fetched_at: Option<i64>, now_ms: i64) -> String {
    let Some(at) = fetched_at else { return "never fetched".to_string() };
    let seconds = ((now_ms - at) / 1000).max(0);
    match seconds {
        0..=59 => "fetched just now".to_string(),
        60..=3599 => format!("fetched {} min ago", seconds / 60),
        3600..=86_399 => format!("fetched {} h ago", seconds / 3600),
        _ => format!("fetched {} d ago", seconds / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_follow_the_swift_format() {
        let now = 1_800_000_000_000;
        assert_eq!(fetched_text(None, now), "never fetched");
        assert_eq!(fetched_text(Some(now - 59_999), now), "fetched just now");
        assert_eq!(fetched_text(Some(now - 60_000), now), "fetched 1 min ago");
        assert_eq!(fetched_text(Some(now - 3_599_000), now), "fetched 59 min ago");
        assert_eq!(fetched_text(Some(now - 3_600_000), now), "fetched 1 h ago");
        assert_eq!(fetched_text(Some(now - 86_399_000), now), "fetched 23 h ago");
        assert_eq!(fetched_text(Some(now - 86_400_000), now), "fetched 1 d ago");
        assert_eq!(fetched_text(Some(now + 5_000), now), "fetched just now");
    }
}
