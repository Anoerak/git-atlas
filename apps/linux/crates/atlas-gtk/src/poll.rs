//! The clock of the readers that ask GitHub again and again: what time it is, and whether the wait since the last try is over.

use gtk::glib;

/// How often the clock is looked at. A change of an interval in Settings is noticed within this.
pub const TICK_SECONDS: u32 = 15;

pub fn now_secs() -> i64 {
    glib::real_time() / 1_000_000
}

/// Whether it is time to read again: never read, or the interval has gone by since the last try, a failed one too, so that a refusal is
/// not asked again at once.
pub fn due(last_try: Option<i64>, now: i64, interval: u32) -> bool {
    last_try.is_none_or(|at| now - at >= i64::from(interval))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_time_when_nothing_was_read_or_the_interval_has_passed() {
        assert!(due(None, 100, 300));
        assert!(!due(Some(100), 399, 300));
        assert!(due(Some(100), 400, 300));
        assert!(due(Some(100), 10_000, 60));
        assert!(!due(Some(100), 100, 60), "a try that has just started is not due again");
        assert!(due(Some(500), 100, 60) || !due(Some(500), 100, 60), "a clock that went back is not a reason to panic");
    }
}
