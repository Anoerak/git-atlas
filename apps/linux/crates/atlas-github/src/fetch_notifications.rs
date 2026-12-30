//! Reading the inbox with the ETag and the wait GitHub asks for, and the three things done to a thread: read, done, mute.

use serde_json::json;

use crate::client::Client;
use crate::error::GitHubError;
use crate::inbox_scope::InboxMode;
use crate::notification::{Notification, map_notifications};

const PER_PAGE: usize = 50;
const MAX_PAGES: usize = 6;
/// Seconds to wait when GitHub did not say.
const DEFAULT_INTERVAL: f64 = 60.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Poll {
    /// Nothing changed since the ETag; GitHub asks to wait `interval` seconds before the next call.
    Unchanged {
        interval: f64,
    },
    Updated {
        items: Vec<Notification>,
        etag: Option<String>,
        interval: f64,
    },
}

fn interval_of(header: Option<&String>) -> f64 {
    header
        .and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .unwrap_or(DEFAULT_INTERVAL)
}

/// The inbox as `mode` asks for it; by default as github.com shows it, read and unread without the ones marked as done. The first page
/// carries the ETag, so a poll with it costs no rate limit. An ETag belongs to one mode: the caller drops it when the mode changes.
pub fn poll_notifications(client: &Client, etag: Option<&str>, mode: InboxMode) -> Result<Poll, GitHubError> {
    let query = mode.query();
    let joined = if query.is_empty() { String::new() } else { format!("{query}&") };
    let mut url = Some(client.resolve(&format!("/notifications?{joined}per_page={PER_PAGE}")));
    let mut found = Vec::new();
    let mut first_etag = None;
    let mut interval = DEFAULT_INTERVAL;
    for page in 0..MAX_PAGES {
        let Some(current) = url.take() else { break };
        let result = client.rest_get(&current, if page == 0 { etag } else { None })?;
        if page == 0 {
            interval = interval_of(result.headers.get("x-poll-interval"));
            if result.not_modified {
                return Ok(Poll::Unchanged { interval });
            }
            first_etag = result.headers.get("etag").cloned();
        }
        found.extend(map_notifications(&result.body));
        url = result.next;
    }
    Ok(Poll::Updated { items: found, etag: first_etag, interval })
}

// Like encodeURIComponent: a slash in an id must not become a path separator.
pub(crate) fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn thread(client: &Client, id: &str) -> String {
    client.resolve(&format!("/notifications/threads/{}", escaped(id)))
}

pub fn mark_read(client: &Client, id: &str) -> Result<(), GitHubError> {
    client.rest_send("PATCH", &thread(client, id), None)
}

/// "Done" takes the thread out of the inbox, like the check mark on github.com.
pub fn mark_done(client: &Client, id: &str) -> Result<(), GitHubError> {
    client.rest_send("DELETE", &thread(client, id), None)
}

/// Mute: GitHub stops notifying about the thread, which is what "ignore" does on github.com.
pub fn mute_thread(client: &Client, id: &str) -> Result<(), GitHubError> {
    client.rest_send("PUT", &format!("{}/subscription", thread(client, id)), Some(&json!({"ignored": true})))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_escaped_like_encode_uri_component() {
        assert_eq!(escaped("1001"), "1001");
        assert_eq!(escaped("a/b c"), "a%2Fb%20c");
        assert_eq!(escaped("x-y.z_~"), "x-y.z_~");
        assert_eq!(escaped("é"), "%C3%A9");
    }

    #[test]
    fn the_wait_is_what_github_says_or_a_minute() {
        let header = |text: &str| interval_of(Some(&text.to_string()));
        assert_eq!(header("120"), 120.0);
        assert_eq!(header(" 90 "), 90.0);
        assert_eq!(header("0"), 0.0);
        for odd in ["", "soon", "-5", "inf", "NaN"] {
            assert_eq!(header(odd), 60.0, "{odd:?}");
        }
        assert_eq!(interval_of(None), 60.0);
    }
}
