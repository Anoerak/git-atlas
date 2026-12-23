//! Port of age-text.swift: how long ago a moment was, in the app's words.
//! "now", "12 min", "3 h", "Yesterday", then the date, with the year only when it is another one. There are no days, weeks or months.

use gtk::glib;

// Days since 1970-01-01 of a calendar date, so that two dates can be told apart by whole days whatever the clock changes in between.
fn civil_days(year: i32, month: i32, day: i32) -> i64 {
    let (y, m) = if month <= 2 { (year as i64 - 1, month as i64 + 9) } else { (year as i64, month as i64 - 3) };
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let day_of_year = (153 * m + 2) / 5 + day as i64 - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}

pub fn age_text(time: i64, now: i64, zone: &glib::TimeZone, sentence: bool) -> String {
    let elapsed = now - time;
    let ago = if sentence { " ago" } else { "" };
    if elapsed < 60 {
        return if sentence { "just now" } else { "now" }.to_string();
    }
    if elapsed < 3600 {
        return format!("{} min{ago}", elapsed / 60);
    }
    let local = |seconds: i64| glib::DateTime::from_unix_utc(seconds).and_then(|moment| moment.to_timezone(zone));
    let (Ok(then), Ok(today)) = (local(time), local(now)) else { return String::new() };
    let days = civil_days(today.year(), today.month(), today.day_of_month()) - civil_days(then.year(), then.month(), then.day_of_month());
    if days <= 0 {
        return format!("{} h{ago}", elapsed / 3600);
    }
    if days == 1 {
        return if sentence { "yesterday" } else { "Yesterday" }.to_string();
    }
    let format = if then.year() == today.year() { "%-d %b" } else { "%-d %b %Y" };
    let date = then.format(format).map(String::from).unwrap_or_default();
    if sentence { format!("on {date}") } else { date }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_797_930_000; // 2026-12-22T09:00:00Z

    fn text(iso: &str, sentence: bool) -> String {
        let moment = glib::DateTime::from_iso8601(iso, None).unwrap().to_unix();
        age_text(moment, NOW, &glib::TimeZone::utc(), sentence)
    }

    #[test]
    fn now_is_what_the_test_says_it_is() {
        assert_eq!(glib::DateTime::from_iso8601("2026-12-22T09:00:00Z", None).unwrap().to_unix(), NOW);
    }

    #[test]
    fn column_words() {
        assert_eq!(text("2026-12-22T08:59:40Z", false), "now");
        assert_eq!(text("2026-12-22T08:55:00Z", false), "5 min");
        assert_eq!(text("2026-12-22T06:00:00Z", false), "3 h");
        assert_eq!(text("2026-12-21T22:00:00Z", false), "Yesterday");
        assert_eq!(text("2026-12-17T10:00:00Z", false), "17 Dec");
        assert_eq!(text("2025-12-15T10:00:00Z", false), "15 Dec 2025");
    }

    #[test]
    fn sentence_words() {
        assert_eq!(text("2026-12-22T08:59:40Z", true), "just now");
        assert_eq!(text("2026-12-22T08:55:00Z", true), "5 min ago");
        assert_eq!(text("2026-12-22T06:00:00Z", true), "3 h ago");
        assert_eq!(text("2026-12-21T22:00:00Z", true), "yesterday");
        assert_eq!(text("2026-12-17T10:00:00Z", true), "on 17 Dec");
    }

    #[test]
    fn a_moment_in_the_future_is_now_and_new_year_counts_yesterday() {
        assert_eq!(text("2026-12-22T09:05:00Z", false), "now");
        assert_eq!(text("2026-12-23T09:05:00Z", false), "now");
        let new_year = glib::DateTime::from_iso8601("2027-01-01T08:00:00Z", None).unwrap().to_unix();
        let before = glib::DateTime::from_iso8601("2026-12-31T20:00:00Z", None).unwrap().to_unix();
        assert_eq!(age_text(before, new_year, &glib::TimeZone::utc(), false), "Yesterday");
        let leap = glib::DateTime::from_iso8601("2028-12-30T20:00:00Z", None).unwrap().to_unix();
        let leap_now = glib::DateTime::from_iso8601("2029-01-01T08:00:00Z", None).unwrap().to_unix();
        assert_eq!(age_text(leap, leap_now, &glib::TimeZone::utc(), false), "30 Dec 2028");
        assert_eq!(civil_days(1970, 1, 1), 0);
        assert_eq!(civil_days(2026, 12, 22), 20_809);
    }
}
