//! GraphQL and REST calls with the token of the signed-in user. Retries and waits follow the extension's rules. Calls block the calling
//! thread, so they belong on a worker thread; the cancel token ends a wait or a request early.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use atlas_core::{CancelToken, tlf};
use serde_json::{Value, json};

use crate::endpoints::Endpoints;
use crate::error::{GitHubError, SECONDARY_LIMIT_WAIT, mentions_saml, rate_limit_wait, refusal_text};
use crate::graphql::{GraphqlResponse, read_graphql};
use crate::hosts::service;
use crate::rest::{RestPage, next_link};
use crate::transport::{Request, Response, Transport, TransportError};

const MAX_ATTEMPTS: u32 = 3;
const BASE_BACKOFF: f64 = 1.0;
const MAX_WAIT: f64 = 30.0;
const USER_AGENT: &str = "git-atlas-linux";

type Token = Box<dyn Fn() -> Option<String> + Send + Sync>;
type Clock = Box<dyn Fn() -> i64 + Send + Sync>;
type Sleep = Box<dyn Fn(Duration, &CancelToken) + Send + Sync>;
type Note = Box<dyn Fn(&str) + Send + Sync>;

enum Attempt {
    Done(GraphqlResponse),
    Retry(f64, GitHubError),
}

pub struct Client {
    endpoints: Endpoints,
    transport: Box<dyn Transport>,
    token: Token,
    clock: Clock,
    sleep: Sleep,
    on_retry: Option<Note>,
    cancel: CancelToken,
}

fn system_clock() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// Sleeps in short steps so that a cancel ends the wait.
pub fn sleep_until_cancelled(wait: Duration, cancel: &CancelToken) {
    let end = Instant::now() + wait;
    while !cancel.is_cancelled() {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        std::thread::sleep(left.min(Duration::from_millis(50)));
    }
}

impl Client {
    pub fn new(
        endpoints: Endpoints,
        transport: Box<dyn Transport>,
        token: impl Fn() -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            endpoints,
            transport,
            token: Box::new(token),
            clock: Box::new(system_clock),
            sleep: Box::new(sleep_until_cancelled),
            on_retry: None,
            cancel: CancelToken::new(),
        }
    }

    /// Unix seconds. Replaceable, so a test knows what "now" is.
    pub fn with_clock(mut self, clock: impl Fn() -> i64 + Send + Sync + 'static) -> Self {
        self.clock = Box::new(clock);
        self
    }

    /// Replaceable, so a test does not wait.
    pub fn with_sleep(mut self, sleep: impl Fn(Duration, &CancelToken) + Send + Sync + 'static) -> Self {
        self.sleep = Box::new(sleep);
        self
    }

    /// Told before each retry, such as "GitHub is unavailable (502); retrying in 1 s".
    pub fn on_retry(mut self, note: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.on_retry = Some(Box::new(note));
        self
    }

    pub fn with_cancel(mut self, cancel: CancelToken) -> Self {
        self.cancel = cancel;
        self
    }

    pub fn endpoints(&self) -> &Endpoints {
        &self.endpoints
    }

    pub fn resolve(&self, path: &str) -> String {
        format!("{}{path}", self.endpoints.rest)
    }

    fn now(&self) -> i64 {
        (self.clock)()
    }

    fn after(&self, wait: f64) -> i64 {
        self.now() + wait.ceil() as i64
    }

    pub(crate) fn request(
        &self,
        url: &str,
        method: &str,
        accept: &str,
        body: Option<Vec<u8>>,
        etag: Option<&str>,
    ) -> Result<Request, GitHubError> {
        let token = (self.token)().ok_or(GitHubError::NotSignedIn)?;
        let mut headers = vec![
            ("Authorization".to_string(), format!("bearer {token}")),
            ("User-Agent".to_string(), USER_AGENT.to_string()),
            ("Accept".to_string(), accept.to_string()),
        ];
        if let Some(etag) = etag {
            headers.push(("If-None-Match".to_string(), etag.to_string()));
        }
        if body.is_some() {
            headers.push(("Content-Type".to_string(), "application/json".to_string()));
        }
        Ok(Request { method: method.to_string(), url: url.to_string(), headers, body, no_redirect: false })
    }

    pub(crate) fn send(&self, request: &Request) -> Result<Response, GitHubError> {
        if self.cancel.is_cancelled() {
            return Err(GitHubError::Cancelled);
        }
        self.transport.send(request, &self.cancel).map_err(|error| match error {
            TransportError::Cancelled => GitHubError::Cancelled,
            TransportError::Failed(text) => GitHubError::Network(tlf!("Network error: {error}", error = text)),
        })
    }

    pub(crate) fn failure(&self, result: &Response) -> GitHubError {
        let text = String::from_utf8_lossy(&result.body);
        match result.status {
            401 => GitHubError::Rejected,
            403 if result.headers.contains_key("x-github-sso") || mentions_saml(&text) => GitHubError::Saml,
            403 | 429 => match rate_limit_wait(&result.headers, self.now()) {
                None if result.status == 403 => {
                    GitHubError::Api(tlf!("{service} denied access (403)", service = service()))
                }
                wait => GitHubError::RateLimited { retry_at: self.after(wait.unwrap_or(SECONDARY_LIMIT_WAIT)) },
            },
            500.. => GitHubError::Network(tlf!(
                "{service} is unavailable ({status})",
                service = service(),
                status = result.status
            )),
            status => GitHubError::Api(tlf!("{service} returned {status}", service = service(), status = status)),
        }
    }

    fn pause(&self, wait: f64) -> Result<(), GitHubError> {
        (self.sleep)(Duration::from_secs_f64(wait), &self.cancel);
        if self.cancel.is_cancelled() { Err(GitHubError::Cancelled) } else { Ok(()) }
    }

    // MARK: GraphQL

    pub fn graphql(&self, query: &str, variables: Value) -> Result<GraphqlResponse, GitHubError> {
        let body = json!({"query": query, "variables": variables}).to_string().into_bytes();
        let mut attempt = 1;
        loop {
            match self.graphql_attempt(&body, attempt)? {
                Attempt::Done(response) => return Ok(response),
                Attempt::Retry(wait, error) => {
                    if attempt >= MAX_ATTEMPTS {
                        return Err(error);
                    }
                    if let Some(note) = &self.on_retry {
                        note(&format!("{}; retrying in {} s", error.message(), wait.round() as i64));
                    }
                    self.pause(wait)?;
                    attempt += 1;
                }
            }
        }
    }

    fn graphql_attempt(&self, body: &[u8], attempt: u32) -> Result<Attempt, GitHubError> {
        let backoff = BASE_BACKOFF * 2f64.powi(attempt as i32 - 1);
        let request = self.request(&self.endpoints.graphql, "POST", "application/json", Some(body.to_vec()), None)?;
        let result = match self.send(&request) {
            Ok(result) => result,
            Err(error @ GitHubError::Network(_)) => return Ok(Attempt::Retry(backoff, error)),
            Err(error) => return Err(error),
        };
        match result.status {
            200..=299 => read_graphql(&result.body, self.now()).map(Attempt::Done),
            401 => Err(GitHubError::Rejected),
            403 | 429 => {
                let wait = rate_limit_wait(&result.headers, self.now());
                if wait.is_none() && result.status == 403 {
                    return Err(GitHubError::Api(tlf!("{service} denied access (403)", service = service())));
                }
                let wait = wait.unwrap_or(SECONDARY_LIMIT_WAIT);
                let error = GitHubError::RateLimited { retry_at: self.after(wait) };
                if wait > MAX_WAIT { Err(error) } else { Ok(Attempt::Retry(wait, error)) }
            }
            500.. => Ok(Attempt::Retry(
                backoff,
                GitHubError::Network(tlf!(
                    "{service} is unavailable ({status})",
                    service = service(),
                    status = result.status
                )),
            )),
            status => Err(GitHubError::Api(tlf!("{service} returned {status}", service = service(), status = status))),
        }
    }

    /// A write, tried once: a repeat after a lost answer could post a comment twice. A refusal comes back as GitHub's own sentence.
    pub fn graphql_write(&self, query: &str, variables: Value) -> Result<GraphqlResponse, GitHubError> {
        let body = json!({"query": query, "variables": variables}).to_string().into_bytes();
        match self.graphql_attempt(&body, 1)? {
            Attempt::Done(response) => Ok(response),
            Attempt::Retry(_, error) => Err(error),
        }
    }

    // MARK: REST

    /// With `etag`, GitHub answers 304 when nothing changed since that version.
    pub fn rest_get(&self, url: &str, etag: Option<&str>) -> Result<RestPage, GitHubError> {
        let request = self.request(url, "GET", "application/vnd.github+json", None, etag)?;
        let result = self.send(&request)?;
        if result.status == 304 {
            return Ok(RestPage { body: Value::Null, headers: result.headers, next: None, not_modified: true });
        }
        if !(200..300).contains(&result.status) {
            return Err(self.failure(&result));
        }
        let Ok(body) = serde_json::from_slice(&result.body) else {
            return Err(GitHubError::Api(tlf!("{service} returned an unreadable response", service = service())));
        };
        let next = next_link(result.headers.get("link").map(String::as_str));
        Ok(RestPage { body, headers: result.headers, next, not_modified: false })
    }

    pub fn rest_send(&self, method: &str, url: &str, body: Option<&Value>) -> Result<(), GitHubError> {
        let request = self.request(
            url,
            method,
            "application/vnd.github+json",
            body.map(|body| body.to_string().into_bytes()),
            None,
        )?;
        let result = self.send(&request)?;
        if (200..300).contains(&result.status) { Ok(()) } else { Err(self.failure(&result)) }
    }

    /// A write that returns what GitHub answered (`Null` for nothing), tried once. A refusal carries GitHub's own sentence, such as
    /// "Pull Request is not mergeable", since that is what says why.
    pub fn rest_write(&self, method: &str, url: &str, body: Option<&Value>) -> Result<Value, GitHubError> {
        let request = self.request(
            url,
            method,
            "application/vnd.github+json",
            body.map(|body| body.to_string().into_bytes()),
            None,
        )?;
        let result = self.send(&request)?;
        if (200..300).contains(&result.status) {
            return Ok(serde_json::from_slice(&result.body).unwrap_or(Value::Null));
        }
        Err(match self.failure(&result) {
            GitHubError::Api(plain) => {
                refusal_text(result.status, &result.body).map_or(GitHubError::Api(plain), GitHubError::Api)
            }
            other => other,
        })
    }
}
