//! Signing in, picking up a saved sign-in at start and signing out: what the macOS app's GitHubModel does with the token and the
//! host, as plain calls that block. The window runs them on a worker thread.

use atlas_core::text::tl;
use atlas_core::tlf;

use crate::client::Client;
use crate::endpoints::{DOT_COM, normalize_host};
use crate::error::GitHubError;
use crate::hosts::service;
use crate::token_info::{TokenInfo, check_token};
use crate::token_store::{TokenStore, TokenStoreError};

/// Whose token is signed in, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub host: String,
    pub info: TokenInfo,
}

/// Builds the client for a host and a token, so that the caller picks the transport and where the API lives.
pub type MakeClient<'a> = &'a dyn Fn(&str, String) -> Client;

/// Where a start with a saved token ends up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Restored {
    SignedIn(Account),
    /// Signed out, with the reason when there is one worth showing.
    SignedOut(Option<String>),
}

/// The host as the app keeps it: github.com when nothing was typed.
pub fn host_or_default(text: &str) -> String {
    match normalize_host(text) {
        empty if empty.is_empty() => DOT_COM.to_string(),
        host => host,
    }
}

/// Asks GitHub whose the saved token is. A rejected token is removed; a token that could not be checked for lack of a connection stays.
pub fn restore(store: &dyn TokenStore, make: MakeClient, host_text: &str) -> Restored {
    let host = host_or_default(host_text);
    let token = match store.read(&host) {
        Ok(Some(token)) => token,
        Ok(None) => return Restored::SignedOut(None),
        Err(error) => {
            return Restored::SignedOut(Some(tlf!("The Secret Service could not be read: {error}", error = error)));
        }
    };
    match check_token(&make(&host, token)) {
        Ok(info) => Restored::SignedIn(Account { host, info }),
        Err(GitHubError::Rejected) => {
            let _ = store.delete(&host);
            Restored::SignedOut(Some(tlf!(
                "{service} rejected the saved token. Create a new one and sign in again.",
                service = service()
            )))
        }
        Err(error) => Restored::SignedOut(Some(tlf!(
            "Could not reach {service}: {error}. The saved token is kept.",
            service = service(),
            error = error.message()
        ))),
    }
}

/// Checks the token with GitHub and, only if it is good, keeps it. The error is the sentence to show.
pub fn sign_in(store: &dyn TokenStore, make: MakeClient, host_text: &str, token: &str) -> Result<Account, String> {
    let host = host_or_default(host_text);
    let token = token.trim();
    if token.is_empty() {
        return Err(tl("Paste a token first."));
    }
    let info = check_token(&make(&host, token.to_string())).map_err(|error| error.message())?;
    store.save(&host, token).map_err(|error| tlf!("The Secret Service refused the token: {error}", error = error))?;
    Ok(Account { host, info })
}

pub fn sign_out(store: &dyn TokenStore, host: &str) -> Result<(), TokenStoreError> {
    store.delete(host)
}
