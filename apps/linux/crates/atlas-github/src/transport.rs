//! One HTTP round trip. Tests and the local stand-in server go through the same trait the real session does.

use std::collections::HashMap;
use std::fmt;

use atlas_core::CancelToken;

/// Header names in lower case.
pub type Headers = HashMap<String, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    /// Answer with the redirect itself instead of following it: for a request whose headers must not reach the next address.
    pub no_redirect: bool,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub headers: Headers,
    pub body: Vec<u8>,
}

impl Response {
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self { status, headers: Headers::new(), body: body.into() }
    }

    pub fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers.insert(name.to_ascii_lowercase(), value.to_string());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    Cancelled,
    Failed(String),
}

impl fmt::Display for TransportError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => out.write_str("cancelled"),
            Self::Failed(text) => out.write_str(text),
        }
    }
}

/// Sends a request and waits for the answer, on the calling thread. Stops early with `Cancelled` once the token is set.
pub trait Transport: Send + Sync {
    fn send(&self, request: &Request, cancel: &CancelToken) -> Result<Response, TransportError>;
}
