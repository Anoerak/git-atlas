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

/// How long ago the repository fetched, for the window to word: never, just now, or a count of minutes, hours or days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchAge {
    Never,
    JustNow,
    Minutes(i64),
    Hours(i64),
    Days(i64),
}

/// From epoch milliseconds: under a minute is just now, then minutes up to an hour, hours up to a day, then days.
pub fn fetch_age(fetched_at: Option<i64>, now_ms: i64) -> FetchAge {
    let Some(at) = fetched_at else { return FetchAge::Never };
    let seconds = ((now_ms - at) / 1000).max(0);
    match seconds {
        0..=59 => FetchAge::JustNow,
        60..=3599 => FetchAge::Minutes(seconds / 60),
        3600..=86_399 => FetchAge::Hours(seconds / 3600),
        _ => FetchAge::Days(seconds / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_age_follows_the_swift_steps() {
        let now = 1_800_000_000_000;
        assert_eq!(fetch_age(None, now), FetchAge::Never);
        assert_eq!(fetch_age(Some(now - 59_999), now), FetchAge::JustNow);
        assert_eq!(fetch_age(Some(now - 60_000), now), FetchAge::Minutes(1));
        assert_eq!(fetch_age(Some(now - 3_599_000), now), FetchAge::Minutes(59));
        assert_eq!(fetch_age(Some(now - 3_600_000), now), FetchAge::Hours(1));
        assert_eq!(fetch_age(Some(now - 86_399_000), now), FetchAge::Hours(23));
        assert_eq!(fetch_age(Some(now - 86_400_000), now), FetchAge::Days(1));
        assert_eq!(fetch_age(Some(now + 5_000), now), FetchAge::JustNow);
    }
}
