//! Signing in with an OAuth app's client ID and no secret (the device flow): GitHub gives a code, the person approves it on the host in
//! a browser, with the organisation's single sign-on if there is one, and the token comes back. It is an ordinary OAuth token, so the
//! notifications keep working. Calls block, so they belong on a worker thread.

use std::fmt;
use std::time::Duration;

use atlas_core::text::tl;
use atlas_core::{CancelToken, tlf};
use serde_json::Value;

use crate::endpoints::Endpoints;
use crate::hosts::service;
use crate::json::Lenient;
use crate::transport::{Request, Transport, TransportError};

/// The scopes the app reads with, as for a classic token.
pub const SCOPE: &str = "repo read:org";

/// What reading and changing the projects of a pull request needs on top of it. Asked for only when the person turns it on, because
/// it lets the token read and change their projects and not only their repositories.
pub const PROJECT_SCOPE: &str = "project";

pub fn scope(projects: bool) -> String {
    if projects { format!("{SCOPE} {PROJECT_SCOPE}") } else { SCOPE.to_string() }
}

/// The code to type on GitHub and where to type it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_url: String,
    /// Seconds between two asks.
    pub interval: u64,
    /// Seconds the code lives.
    pub expires_in: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceFlowError {
    NotEnabled,
    Expired,
    Denied,
    Failed(String),
    Cancelled,
}

impl DeviceFlowError {
    pub fn message(&self) -> String {
        match self {
            // Translators: "Enable Device Flow" is the name of a checkbox on GitHub, which is in English.
            Self::NotEnabled => tlf!(
                "Device flow is not enabled for this OAuth app. Tick Enable Device Flow in the app's settings on {service}.",
                service = service()
            ),
            Self::Expired => tl("The code expired before it was approved. Start again."),
            Self::Denied => tlf!("The sign-in was cancelled on {service}.", service = service()),
            Self::Failed(text) => text.clone(),
            Self::Cancelled => tl("The sign-in was cancelled."),
        }
    }
}

impl fmt::Display for DeviceFlowError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.message())
    }
}

impl std::error::Error for DeviceFlowError {}

pub struct DeviceFlow<'a> {
    pub endpoints: &'a Endpoints,
    pub client_id: &'a str,
    pub transport: &'a dyn Transport,
}

// A value in a form body: everything but letters, digits and "-._~:" is written as %XX.
fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~:".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

impl DeviceFlow<'_> {
    pub fn start(&self, scope: &str, cancel: &CancelToken) -> Result<DeviceCode, DeviceFlowError> {
        let body = self.post("login/device/code", &[("client_id", self.client_id), ("scope", scope)], cancel)?;
        check(&body)?;
        let text = |key: &str| body[key].text().map(str::to_string).filter(|text| !text.is_empty());
        let (Some(device_code), Some(user_code), Some(verification_url)) =
            (text("device_code"), text("user_code"), text("verification_uri"))
        else {
            return Err(DeviceFlowError::Failed(tlf!("{service} did not return a sign-in code", service = service())));
        };
        let seconds = |key: &str, otherwise: u64| {
            body[key].int().filter(|seconds| *seconds > 0).map_or(otherwise, |seconds| seconds as u64)
        };
        Ok(DeviceCode {
            device_code,
            user_code,
            verification_url,
            interval: seconds("interval", 5),
            expires_in: seconds("expires_in", 900),
        })
    }

    /// Asks every `interval` seconds until the code is approved, refused or expired. `wait` is replaceable so that a test does not sleep;
    /// a cancel ends the wait and the polling.
    pub fn token(
        &self,
        code: &DeviceCode,
        cancel: &CancelToken,
        wait: impl Fn(Duration, &CancelToken),
    ) -> Result<String, DeviceFlowError> {
        let mut interval = code.interval.max(1);
        let mut waited = 0;
        while waited <= code.expires_in {
            wait(Duration::from_secs(interval), cancel);
            if cancel.is_cancelled() {
                return Err(DeviceFlowError::Cancelled);
            }
            waited += interval;
            let fields = [
                ("client_id", self.client_id),
                ("device_code", code.device_code.as_str()),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ];
            let body = self.post("login/oauth/access_token", &fields, cancel)?;
            if let Some(token) = body["access_token"].text().filter(|token| !token.is_empty()) {
                return Ok(token.to_string());
            }
            match body["error"].text() {
                Some("slow_down") => {
                    interval = body["interval"]
                        .int()
                        .filter(|seconds| *seconds > 0)
                        .map_or(interval + 5, |seconds| seconds as u64);
                    continue;
                }
                Some("authorization_pending") => continue,
                _ => {}
            }
            check(&body)?;
            return Err(DeviceFlowError::Failed(tlf!("{service} returned no token", service = service())));
        }
        Err(DeviceFlowError::Expired)
    }

    fn post(&self, path: &str, fields: &[(&str, &str)], cancel: &CancelToken) -> Result<Value, DeviceFlowError> {
        let mut sorted = fields.to_vec();
        sorted.sort_by_key(|(name, _)| *name);
        let body = sorted.iter().map(|(name, value)| format!("{name}={}", encode(value))).collect::<Vec<_>>().join("&");
        let request = Request {
            method: "POST".into(),
            url: format!("{}/{path}", self.endpoints.login.trim_end_matches('/')),
            headers: vec![
                ("Accept".into(), "application/json".into()),
                ("Content-Type".into(), "application/x-www-form-urlencoded".into()),
                ("User-Agent".into(), "Git Atlas".into()),
            ],
            body: Some(body.into_bytes()),
            no_redirect: false,
        };
        let response = match self.transport.send(&request, cancel) {
            Ok(response) => response,
            Err(TransportError::Cancelled) => return Err(DeviceFlowError::Cancelled),
            Err(TransportError::Failed(text)) => {
                return Err(DeviceFlowError::Failed(tlf!("Network error: {error}", error = text)));
            }
        };
        match serde_json::from_slice::<Value>(&response.body) {
            Ok(body) if body.is_object() => Ok(body),
            _ => Err(DeviceFlowError::Failed(tlf!(
                "{service} returned {status}",
                service = service(),
                status = response.status
            ))),
        }
    }
}

fn check(body: &Value) -> Result<(), DeviceFlowError> {
    let Some(error) = body["error"].text() else { return Ok(()) };
    Err(match error {
        "device_flow_disabled" => DeviceFlowError::NotEnabled,
        "expired_token" => DeviceFlowError::Expired,
        "access_denied" => DeviceFlowError::Denied,
        other => DeviceFlowError::Failed(body["error_description"].text().unwrap_or(other).to_string()),
    })
}
