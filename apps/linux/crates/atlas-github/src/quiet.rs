//! "Quiet for 1 hour": no banner and no toast until a moment, kept as seconds since 1970. Port of the quiet state of the macOS controls.

/// How long a quiet lasts once it is asked for.
pub const HOUR: i64 = 3600;

/// Whether the moment `until` is still ahead of `now`. Zero, and anything that has passed, is not quiet.
pub fn is_quiet(until: i64, now: i64) -> bool {
    until > now
}

/// The end of a quiet that starts now.
pub fn start(now: i64) -> i64 {
    now.saturating_add(HOUR)
}

/// Whole minutes left, rounded up, so that the last seconds still say one; zero when it is over.
pub fn minutes_left(until: i64, now: i64) -> i64 {
    (until - now).max(0).saturating_add(59) / 60
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quiet_lasts_until_its_moment_and_zero_is_not_quiet() {
        assert!(!is_quiet(0, 1_000));
        assert!(is_quiet(start(1_000), 1_000));
        assert!(is_quiet(start(1_000), 1_000 + HOUR - 1));
        assert!(!is_quiet(start(1_000), 1_000 + HOUR));
    }

    #[test]
    fn the_minutes_left_round_up_and_never_go_below_zero() {
        let until = start(0);
        assert_eq!(minutes_left(until, 0), 60);
        assert_eq!(minutes_left(until, HOUR - 1), 1);
        assert_eq!(minutes_left(until, HOUR), 0);
        assert_eq!(minutes_left(until, HOUR + 500), 0);
    }
}
