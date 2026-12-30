//! The few date calculations the GitHub side needs, with no date crate: a timestamp read into Unix time and the age column.

// Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

pub(crate) fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn digits(text: &str, length: usize) -> Option<i64> {
    (text.len() == length && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

// "+01:00", "-0530" or "Z" as minutes east of UTC.
fn offset_minutes(text: &str) -> Option<i64> {
    if text == "Z" {
        return Some(0);
    }
    let sign = match text.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let rest = &text[1..];
    let (hours, minutes) = match rest.split_once(':') {
        Some((hours, minutes)) => (digits(hours, 2)?, digits(minutes, 2)?),
        None => (digits(rest.get(..2)?, 2)?, digits(rest.get(2..)?, 2)?),
    };
    (hours < 24 && minutes < 60).then_some(sign * (hours * 60 + minutes))
}

/// An ISO 8601 timestamp as GitHub writes it (`2026-12-16T08:59:40Z`, a fraction and an offset also read) in Unix milliseconds.
pub fn parse_timestamp_ms(text: &str) -> Option<i64> {
    let (date, rest) = text.trim().split_once('T')?;
    let mut parts = date.split('-');
    let (year, month, day) = (digits(parts.next()?, 4)?, digits(parts.next()?, 2)?, digits(parts.next()?, 2)?);
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=days_in_month(year, month)).contains(&day) {
        return None;
    }
    let at = rest.find(['Z', '+', '-'])?;
    let (clock, zone) = rest.split_at(at);
    let (clock, fraction) = clock.split_once('.').map_or((clock, ""), |(clock, fraction)| (clock, fraction));
    let mut parts = clock.split(':');
    let (hour, minute, second) = (digits(parts.next()?, 2)?, digits(parts.next()?, 2)?, digits(parts.next()?, 2)?);
    if parts.next().is_some()
        || hour > 23
        || minute > 59
        || second > 59
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let millis = format!("{fraction:0<3}")[..3].parse::<i64>().ok()?;
    let seconds =
        days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second - offset_minutes(zone)? * 60;
    Some(seconds * 1000 + millis)
}

// The civil date of a day count since 1970-01-01, the inverse of `days_from_civil`.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

/// Unix milliseconds as `2026-12-16T09:00:00Z`, the form the macOS snapshot writes its dates in. The fraction is dropped.
pub fn format_timestamp(ms: i64) -> String {
    let seconds = ms.div_euclid(1000);
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    let clock = seconds.rem_euclid(86_400);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", clock / 3600, clock % 3600 / 60, clock % 60)
}

/// 12m, 3h, 2d: the age column of the tables. Empty for a timestamp that is not one.
pub fn format_age(timestamp: &str, now_ms: i64) -> String {
    let Some(then) = parse_timestamp_ms(timestamp) else { return String::new() };
    let seconds = (now_ms - then).max(0) / 1000;
    match seconds {
        0..3600 => format!("{}m", seconds / 60),
        3600..86_400 => format!("{}h", seconds / 3600),
        _ => format!("{}d", seconds / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timestamp_is_read_with_its_fraction_and_its_offset() {
        assert_eq!(parse_timestamp_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_timestamp_ms("2026-12-16T09:00:00Z"), Some(1_797_411_600_000));
        assert_eq!(parse_timestamp_ms("2026-12-16T09:00:00.5Z"), Some(1_797_411_600_500));
        assert_eq!(parse_timestamp_ms("2026-12-16T09:00:00.123456Z"), Some(1_797_411_600_123));
        assert_eq!(parse_timestamp_ms("2026-12-16T10:00:00+01:00"), Some(1_797_411_600_000));
        assert_eq!(parse_timestamp_ms("2026-12-16T03:30:00-0530"), Some(1_797_411_600_000));
        assert_eq!(parse_timestamp_ms("2024-02-29T00:00:00Z"), Some(1_709_164_800_000));
    }

    #[test]
    fn what_is_not_a_timestamp_is_none() {
        for text in [
            "nonsense",
            "",
            "2026-12-16",
            "2026-13-16T09:00:00Z",
            "2026-02-30T09:00:00Z",
            "2026-12-16T25:00:00Z",
            "2026-12-16T09:00:00",
            "2026-12-16T09:00Z",
            "2026-12-16 09:00:00Z",
        ] {
            assert_eq!(parse_timestamp_ms(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_age_is_minutes_then_hours_then_days_and_never_negative() {
        let now = parse_timestamp_ms("2026-12-16T09:00:00Z").unwrap();
        for (timestamp, age) in [
            ("2026-12-16T08:59:40Z", "0m"),
            ("2026-12-16T08:30:00Z", "30m"),
            ("2026-12-16T08:00:01Z", "59m"),
            ("2026-12-16T08:00:00Z", "1h"),
            ("2026-12-16T03:00:00Z", "6h"),
            ("2026-12-14T09:00:00Z", "2d"),
            ("2026-12-17T09:00:00Z", "0m"),
            ("nonsense", ""),
        ] {
            assert_eq!(format_age(timestamp, now), age, "{timestamp}");
        }
    }
}
