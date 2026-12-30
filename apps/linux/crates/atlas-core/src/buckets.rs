//! The heading a commit date falls under: Today, Yesterday, Last 7 days, then the month. Port of buckets.swift; the extension's
//! buckets.ts is the reference. A day is a day of the local calendar, so the zone is a parameter and the tests can fix it.

use crate::list_rows::Bucket;
use crate::text::{n_, tl};
use crate::tlf;

const FIRST_MONTH_RANK: u32 = 3;
const DAY: i64 = 86_400;
const MONTHS: [&str; 12] = [
    n_("January"),
    n_("February"),
    n_("March"),
    n_("April"),
    n_("May"),
    n_("June"),
    n_("July"),
    n_("August"),
    n_("September"),
    n_("October"),
    n_("November"),
    n_("December"),
];

/// Seconds east of UTC at that instant, in the zone of this machine.
pub fn local_offset(epoch: i64) -> i64 {
    let time = epoch as libc::time_t;
    // SAFETY: localtime_r reads `time` and writes only the struct it is given.
    unsafe {
        let mut parts: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&time, &mut parts).is_null() { 0 } else { parts.tm_gmtoff }
    }
}

fn day_of(epoch: i64, zone: &dyn Fn(i64) -> i64) -> i64 {
    (epoch + zone(epoch)).div_euclid(DAY)
}

/// The year and the month (1 to 12) of a day counted from 1970-01-01.
fn year_and_month(day: i64) -> (i64, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let day_of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    (year_of_era + era * 400 + i64::from(month <= 2), month)
}

/// The heading for a commit made at `epoch` (seconds), seen at `now` (seconds). A smaller rank is newer.
pub fn bucket_of(epoch: i64, now: i64, zone: &dyn Fn(i64) -> i64) -> Bucket {
    let day = day_of(epoch, zone);
    let days = day_of(now, zone) - day;
    let named = |rank: u32, label: String| Bucket { rank, label };
    if days <= 0 {
        return named(0, tl("Today"));
    }
    if days == 1 {
        return named(1, tl("Yesterday"));
    }
    if days < 7 {
        return named(2, tl("Last 7 days"));
    }
    let ((year, month), (this_year, this_month)) = (year_and_month(day), year_and_month(day_of(now, zone)));
    let months_back = (this_year - year) * 12 + this_month - month;
    let name = tl(MONTHS[(month - 1) as usize]);
    if months_back <= 0 {
        return Bucket { rank: FIRST_MONTH_RANK, label: tlf!("Earlier in {month}", month = name) };
    }
    Bucket {
        rank: FIRST_MONTH_RANK + months_back as u32,
        label: if year == this_year { name } else { format!("{name} {year}") },
    }
}
