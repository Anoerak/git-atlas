use std::fmt;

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
    RateLimited { retry_at: i64 },
    Network(String),
    Api(String),
    Cancelled,
}

impl GitHubError {
    pub fn message(&self) -> String {
        match self {
            Self::NotSignedIn => "Not signed in to GitHub".into(),
            Self::Rejected => "GitHub rejected the sign-in token".into(),
            Self::Saml => "GitHub refused the token because of SAML single sign-on".into(),
            Self::RateLimited { .. } => "GitHub rate limit reached".into(),
            Self::Network(text) | Self::Api(text) => text.clone(),
            Self::Cancelled => "The request was cancelled".into(),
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
        let reset = headers.get("x-ratelimit-reset").and_then(|text| text.trim().parse::<f64>().ok()).filter(|reset| *reset > 0.0)?;
        return Some((reset - now as f64).max(0.0));
    }
    None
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
        assert_eq!(rate_limit_wait(&headers(&[("x-ratelimit-remaining", "0"), ("x-ratelimit-reset", "600")]), 100), Some(500.0));
        assert_eq!(rate_limit_wait(&headers(&[("x-ratelimit-remaining", "0"), ("x-ratelimit-reset", "50")]), 100), Some(0.0));
        assert_eq!(rate_limit_wait(&headers(&[("x-ratelimit-remaining", "4"), ("x-ratelimit-reset", "600")]), 100), None);
        assert_eq!(rate_limit_wait(&headers(&[("x-ratelimit-remaining", "0")]), 100), None);
        assert_eq!(rate_limit_wait(&headers(&[]), 100), None);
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
