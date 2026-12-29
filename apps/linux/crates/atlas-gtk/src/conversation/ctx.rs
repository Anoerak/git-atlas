//! What every piece of the page needs to write a time or a link.

use atlas_github::time::parse_timestamp_ms;
use gtk::glib;

use crate::age::age_text;

pub struct Ctx {
    pub web_base: String,
    pub now_ms: i64,
    pub zone: glib::TimeZone,
}

impl Ctx {
    pub fn new(host: &str) -> Self {
        Self { web_base: format!("https://{host}"), now_ms: glib::real_time() / 1000, zone: glib::TimeZone::local() }
    }

    /// "4 h ago" for a GitHub time, nothing when it has none.
    pub fn ago(&self, stamp: &str) -> String {
        parse_timestamp_ms(stamp)
            .map(|ms| age_text(ms / 1000, self.now_ms / 1000, &self.zone, true))
            .unwrap_or_default()
    }
}
