use atlas_core::text::tl;
use atlas_core::tlf;
use serde_json::Value;

use crate::error::{GitHubError, SECONDARY_LIMIT_WAIT, mentions_saml};
use crate::hosts::service;
use crate::json::Lenient;

#[derive(Debug, Clone, PartialEq)]
pub struct GraphqlResponse {
    pub data: Value,
    /// Messages of errors that came with data. SAML errors are reported by `saml_blocked` instead.
    pub warnings: Vec<String>,
    pub saml_blocked: bool,
}

fn message(error: &Value) -> String {
    error["message"].text().map_or_else(|| tl("Unknown GraphQL error"), str::to_string)
}

fn is_saml(error: &Value) -> bool {
    error["extensions"]["saml_failure"].flag() == Some(true) || mentions_saml(&message(error))
}

/// Reads the body of a 2xx answer. `now` is Unix seconds, for the retry time of a rate limit.
pub fn read_graphql(bytes: &[u8], now: i64) -> Result<GraphqlResponse, GitHubError> {
    let Ok(body) = serde_json::from_slice::<Value>(bytes) else {
        return Err(GitHubError::Api(tlf!("{service} returned an unreadable response", service = service())));
    };
    let errors: Vec<&Value> = body["errors"].items().iter().filter(|error| error.is_object()).collect();
    if errors.iter().any(|error| error["type"].text() == Some("RATE_LIMITED")) {
        return Err(GitHubError::RateLimited { retry_at: now + SECONDARY_LIMIT_WAIT as i64 });
    }
    let saml = errors.iter().any(|error| is_saml(error));
    if !body["data"].is_object() {
        if saml {
            return Err(GitHubError::Saml);
        }
        return Err(GitHubError::Api(
            errors
                .first()
                .map_or_else(|| tlf!("{service} returned no data", service = service()), |error| message(error)),
        ));
    }
    let warnings = errors.iter().filter(|error| !is_saml(error)).map(|error| message(error)).collect();
    Ok(GraphqlResponse { data: body["data"].clone(), warnings, saml_blocked: saml })
}
