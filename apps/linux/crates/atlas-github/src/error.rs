use std::fmt;

use atlas_core::text::tl;
use atlas_core::tlf;

use crate::hosts::service;
use crate::transport::Headers;

/// What a wait of "retry after" counts when GitHub gave no time: its secondary limit asks for a minute.
pub const SECONDARY_LIMIT_WAIT: f64 = 60.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitHubError {
    NotSignedIn,
    Rejected,
    /// The organisation enforces SAML single sign-on and the token is not authorised for it.
    Saml,
    /// `retry_at` is in Unix seconds.
    RateLimited {
        retry_at: i64,
    },
    Network(String),
    Api(String),
    Cancelled,
}

impl GitHubError {
    pub fn message(&self) -> String {
        match self {
            Self::NotSignedIn => tlf!("Not signed in to {service}", service = service()),
            Self::Rejected => tlf!("{service} rejected the sign-in token", service = service()),
            Self::Saml => tlf!("{service} refused the token because of SAML single sign-on", service = service()),
            Self::RateLimited { .. } => tlf!("{service} rate limit reached", service = service()),
            Self::Network(text) | Self::Api(text) => text.clone(),
            Self::Cancelled => tl("The request was cancelled"),
        }
    }
}

impl fmt::Display for GitHubError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.message())
    }
}

impl std::error::Error for GitHubError {}

/// How long GitHub asks us to wait, from Retry-After or the reset time of an exhausted limit.
pub fn rate_limit_wait(headers: &Headers, now: i64) -> Option<f64> {
    if let Some(wait) = headers.get("retry-after").and_then(|text| text.trim().parse::<f64>().ok()) {
        return Some(wait);
    }
    if headers.get("x-ratelimit-remaining").is_some_and(|text| text == "0") {
        let reset = headers
            .get("x-ratelimit-reset")
            .and_then(|text| text.trim().parse::<f64>().ok())
            .filter(|reset| *reset > 0.0)?;
        return Some((reset - now as f64).max(0.0));
    }
    None
}

/// What GitHub says in the body of a refusal: its `message` and the first of its `errors`, on one line and cut at 300 characters,
/// with the status. `None` when the body says nothing readable.
pub fn refusal_text(status: u16, body: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let said = |item: &serde_json::Value| item.as_str().or_else(|| item["message"].as_str()).map(str::to_string);
    let message = said(&value["message"])?;
    let detail =
        value["errors"].as_array().and_then(|errors| errors.iter().find_map(said)).filter(|detail| *detail != message);
    let line = match detail {
        Some(detail) => format!("{message}: {detail}"),
        None => message,
    };
    let clean: String = line
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if clean.is_empty() {
        return None;
    }
    let cut: String = clean.chars().take(300).collect();
    Some(if cut.len() < clean.len() { format!("{cut}… ({status})") } else { format!("{cut} ({status})") })
}

/// The word SAML on its own, in any case, as the extension's `\bSAML\b` finds it.
pub fn mentions_saml(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    lower.match_indices("saml").any(|(at, found)| {
        let before = lower[..at].chars().next_back();
        let after = lower[at + found.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(pairs: &[(&str, &str)]) -> Headers {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn the_wait_comes_from_retry_after_or_the_reset_of_an_exhausted_limit() {
        assert_eq!(rate_limit_wait(&headers(&[("retry-after", "2")]), 100), Some(2.0));
        assert_eq!(
            rate_limit_wait(&headers(&[("x-ratelimit-remaining", "0"), ("x-ratelimit-reset", "600")]), 100),
            Some(500.0)
        );
        assert_eq!(
            rate_limit_wait(&headers(&[("x-ratelimit-remaining", "0"), ("x-ratelimit-reset", "50")]), 100),
            Some(0.0)
        );
        assert_eq!(
            rate_limit_wait(&headers(&[("x-ratelimit-remaining", "4"), ("x-ratelimit-reset", "600")]), 100),
            None
        );
        assert_eq!(rate_limit_wait(&headers(&[("x-ratelimit-remaining", "0")]), 100), None);
        assert_eq!(rate_limit_wait(&headers(&[]), 100), None);
    }

    #[test]
    fn a_refusal_reads_as_githubs_sentence_with_its_status() {
        assert_eq!(
            refusal_text(405, br#"{"message":"Pull Request is not mergeable"}"#).as_deref(),
            Some("Pull Request is not mergeable (405)")
        );
        assert_eq!(
            refusal_text(422, br#"{"message":"Validation Failed","errors":[{"resource":"PullRequest","code":"custom","message":"A pull request already exists"}]}"#).as_deref(),
            Some("Validation Failed: A pull request already exists (422)")
        );
        assert_eq!(
            refusal_text(422, br#"{"message":"Validation Failed","errors":["No commits between a and b"]}"#).as_deref(),
            Some("Validation Failed: No commits between a and b (422)")
        );
        assert_eq!(refusal_text(404, b"<html>"), None);
        assert_eq!(refusal_text(404, br#"{"documentation_url":"x"}"#), None);
        assert_eq!(
            refusal_text(403, "{\"message\":\"line\\none\\ttwo\"}".as_bytes()).as_deref(),
            Some("line one two (403)")
        );
        let long = format!(r#"{{"message":"{}"}}"#, "x".repeat(400));
        let text = refusal_text(422, long.as_bytes()).unwrap();
        assert!(text.ends_with("… (422)") && text.chars().count() < 320, "{text}");
    }

    #[test]
    fn saml_counts_as_a_word_only() {
        assert!(mentions_saml("Resource protected by organization SAML enforcement"));
        assert!(mentions_saml("saml"));
        assert!(mentions_saml("(SAML)"));
        assert!(!mentions_saml("the samlike thing"));
        assert!(!mentions_saml("xsaml"));
        assert!(!mentions_saml("saml_failure"));
        assert!(!mentions_saml("nothing here"));
    }
}
