use atlas_core::tlf;

use crate::client::Client;
use crate::error::GitHubError;
use crate::hosts::service;
use crate::json::Lenient;
use crate::sso::sso_authorize_url;
use crate::time::{days_from_civil, days_in_month};

/// What GitHub says about a token: whose it is, what it may do and when it stops working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    pub login: String,
    pub name: Option<String>,
    /// A classic token lists its scopes; a fine-grained one lists none.
    pub scopes: Vec<String>,
    /// Unix seconds.
    pub expires: Option<i64>,
    /// The organisation enforces SAML single sign-on and the token is not authorised for it.
    pub sso_required: bool,
    /// Where GitHub asks that token to be authorised, when it said so.
    pub sso_url: Option<String>,
    /// The profile picture GitHub shows, and the public email if the profile has one (the key to a Gravatar).
    pub avatar_url: Option<String>,
    pub email: Option<String>,
}

impl TokenInfo {
    pub fn is_classic(&self) -> bool {
        !self.scopes.is_empty()
    }

    /// Pull requests of private repositories and the inbox both need the repo scope on a classic token.
    pub fn missing_repo_scope(&self) -> bool {
        self.is_classic() && !self.scopes.iter().any(|scope| scope == "repo")
    }
}

/// "2027-03-01 00:00:00 UTC", as GitHub's token expiry header writes it, in Unix seconds.
pub fn parse_token_expiry(text: &str) -> Option<i64> {
    let (date, time) = text.trim().strip_suffix(" UTC")?.split_once(' ')?;
    let number = |part: Option<&str>| {
        part.filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())).and_then(|p| p.parse::<i64>().ok())
    };
    let mut date = date.split('-');
    let (year, month, day) = (number(date.next())?, number(date.next())?, number(date.next())?);
    let mut time = time.split(':');
    let (hour, minute, second) = (number(time.next())?, number(time.next())?, number(time.next())?);
    if date.next().is_some()
        || time.next().is_some()
        || !(1..=12).contains(&month)
        || !(1..=days_in_month(year, month)).contains(&day)
    {
        return None;
    }
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second)
}

pub fn check_token(client: &Client) -> Result<TokenInfo, GitHubError> {
    let page = client.rest_get(&client.resolve("/user"), None)?;
    let Some(login) = page.body["login"].text() else {
        return Err(GitHubError::Api(tlf!("{service} did not say who the token belongs to", service = service())));
    };
    let header = |name: &str| page.headers.get(name).map(String::as_str);
    Ok(TokenInfo {
        login: login.to_string(),
        name: page.body["name"].text().map(str::to_string),
        scopes: header("x-oauth-scopes")
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|scope| !scope.is_empty())
            .map(str::to_string)
            .collect(),
        expires: header("github-authentication-token-expiration").and_then(parse_token_expiry),
        sso_required: header("x-github-sso").is_some(),
        sso_url: sso_authorize_url(header("x-github-sso")),
        avatar_url: page.body["avatar_url"].text().map(str::to_string),
        email: page.body["email"].text().map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_expiry_header_is_read_as_utc() {
        assert_eq!(parse_token_expiry("2027-03-01 00:00:00 UTC"), Some(1_803_859_200));
        assert_eq!(parse_token_expiry("1970-01-01 00:00:00 UTC"), Some(0));
        assert_eq!(parse_token_expiry("2024-02-29 23:59:59 UTC"), Some(1_709_251_199));
        assert_eq!(parse_token_expiry("2100-02-29 00:00:00 UTC"), None);
        assert_eq!(parse_token_expiry("2027-13-01 00:00:00 UTC"), None);
        assert_eq!(parse_token_expiry("2027-03-01 24:00:00 UTC"), None);
        assert_eq!(parse_token_expiry("2027-03-01 00:00:00"), None);
        assert_eq!(parse_token_expiry("2027-03-01T00:00:00Z"), None);
        assert_eq!(parse_token_expiry("soon"), None);
    }

    #[test]
    fn a_classic_token_needs_the_repo_scope() {
        let mut info = TokenInfo {
            login: "a".into(),
            name: None,
            scopes: vec![],
            expires: None,
            sso_required: false,
            sso_url: None,
            avatar_url: None,
            email: None,
        };
        assert!(!info.is_classic() && !info.missing_repo_scope(), "a fine-grained token lists no scopes");
        info.scopes = vec!["read:org".into()];
        assert!(info.is_classic() && info.missing_repo_scope());
        info.scopes.push("repo".into());
        assert!(!info.missing_repo_scope());
    }
}
