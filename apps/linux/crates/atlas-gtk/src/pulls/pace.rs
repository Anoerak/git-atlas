//! How soon the pull requests are read again: on the interval in Settings, and quicker while something is moving. GitHub has no way to
//! tell a desktop app that a check has finished, so the app asks, and asks more often only when there is something to see.

/// The shortest wait while something is moving. Two searches of one to three points each: a few hundred of the 5000 points an hour.
pub const FAST_SECONDS: u32 = 20;
/// How long after a push the pull request list is read quickly: the pull request is often opened a minute after it.
const AFTER_PUSH: i64 = 600;
/// How long checks that stay pending keep the quick pace on. A check that never ends must not use the quota for ever.
const PENDING_LIMIT: i64 = 1800;

#[derive(Default)]
pub struct Pace {
    pushed: Option<i64>,
    pending_since: Option<i64>,
}

impl Pace {
    pub fn pushed(&mut self, now: i64) {
        self.pushed = Some(now);
        self.pending_since = None;
    }

    /// After each read: how many of the account's own pull requests have checks that are still running.
    pub fn seen(&mut self, pending: usize, now: i64) {
        match (pending > 0, self.pending_since) {
            (true, None) => self.pending_since = Some(now),
            (false, _) => self.pending_since = None,
            (true, Some(_)) => {}
        }
    }

    pub fn quick(&self, now: i64) -> bool {
        self.pushed.is_some_and(|at| now - at < AFTER_PUSH)
            || self.pending_since.is_some_and(|at| now - at < PENDING_LIMIT)
    }

    /// The wait before the next read. A read that failed waits the whole interval, so that a refusal is not asked again every 20 seconds.
    pub fn interval(&self, setting: u32, now: i64, failing: bool) -> u32 {
        if failing || !self.quick(now) { setting } else { setting.min(FAST_SECONDS) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_the_setting_when_nothing_is_moving() {
        let pace = Pace::default();
        assert_eq!(pace.interval(300, 1_000, false), 300);
    }

    #[test]
    fn running_checks_make_it_quick_until_they_end_or_the_limit_passes() {
        let mut pace = Pace::default();
        pace.seen(2, 1_000);
        assert_eq!(pace.interval(300, 1_010, false), 20);
        pace.seen(1, 1_500);
        assert_eq!(pace.interval(300, 1_510, false), 20, "still running, still counted from the first sight");
        assert_eq!(
            pace.interval(300, 1_000 + PENDING_LIMIT, false),
            300,
            "a check that never ends stops using the quota"
        );
        pace.seen(0, 1_600);
        assert_eq!(pace.interval(300, 1_610, false), 300);
        pace.seen(1, 5_000);
        assert_eq!(pace.interval(300, 5_010, false), 20, "new checks start the clock again");
    }

    #[test]
    fn a_push_makes_it_quick_for_ten_minutes_even_before_any_check_exists() {
        let mut pace = Pace::default();
        pace.pushed(1_000);
        assert_eq!(pace.interval(300, 1_000 + AFTER_PUSH - 1, false), 20);
        assert_eq!(pace.interval(300, 1_000 + AFTER_PUSH, false), 300);
    }

    #[test]
    fn a_push_gives_pending_checks_a_new_clock() {
        let mut pace = Pace::default();
        pace.seen(1, 1_000);
        pace.pushed(2_700);
        pace.seen(1, 2_710);
        assert_eq!(pace.interval(300, 2_720 + PENDING_LIMIT - 20, false), 20);
    }

    #[test]
    fn the_setting_is_kept_when_it_is_already_shorter_and_after_a_failure() {
        let mut pace = Pace::default();
        pace.seen(1, 100);
        assert_eq!(pace.interval(10, 110, false), 10);
        assert_eq!(pace.interval(300, 110, true), 300, "a refusal is not asked again every 20 seconds");
    }
}
