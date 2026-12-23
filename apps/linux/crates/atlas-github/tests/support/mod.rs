#![allow(dead_code)]

pub mod parity;

use std::sync::{Arc, Mutex};

use atlas_core::CancelToken;
use atlas_github::{Client, Endpoints, Request, Response, Transport, TransportError};

pub const NOW: i64 = 1_790_000_000;

type Script = dyn Fn(&Request, usize) -> Result<Response, TransportError> + Send + Sync;

/// A transport that answers from a function of the request and of how many calls came so far (the first call is 1).
#[derive(Clone)]
pub struct Stub {
    script: Arc<Script>,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Stub {
    pub fn new(script: impl Fn(&Request, usize) -> Result<Response, TransportError> + Send + Sync + 'static) -> Self {
        Self { script: Arc::new(script), seen: Arc::default() }
    }

    pub fn requests(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }
}

impl Transport for Stub {
    fn send(&self, request: &Request, _cancel: &CancelToken) -> Result<Response, TransportError> {
        let call = {
            let mut seen = self.seen.lock().unwrap();
            seen.push(request.clone());
            seen.len()
        };
        (self.script)(request, call)
    }
}

pub fn answer(status: u16, body: &str, headers: &[(&str, &str)]) -> Result<Response, TransportError> {
    Ok(headers.iter().fold(Response::new(status, body), |response, (name, value)| response.with_header(name, value)))
}

pub fn ok(body: &str) -> Result<Response, TransportError> {
    answer(200, body, &[])
}

/// The seconds each wait asked for, in order. The waits themselves do not happen.
#[derive(Clone, Default)]
pub struct Waits(Arc<Mutex<Vec<f64>>>);

impl Waits {
    pub fn push(&self, seconds: f64) {
        self.0.lock().unwrap().push(seconds);
    }

    pub fn all(&self) -> Vec<f64> {
        self.0.lock().unwrap().clone()
    }
}

pub fn client_for(stub: &Stub, token: Option<&str>, host: &str, waits: &Waits) -> Client {
    let token = token.map(str::to_string);
    let waits = waits.clone();
    Client::new(Endpoints::new(host, None), Box::new(stub.clone()), move || token.clone())
        .with_clock(|| NOW)
        .with_sleep(move |wait, _| waits.0.lock().unwrap().push(wait.as_secs_f64()))
}

pub fn client(stub: &Stub) -> Client {
    client_for(stub, Some("test-token"), "github.com", &Waits::default())
}
