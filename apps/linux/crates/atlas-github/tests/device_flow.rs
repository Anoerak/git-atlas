mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use atlas_core::CancelToken;
use atlas_github::Endpoints;
use atlas_github::device_flow::{DeviceCode, DeviceFlow, DeviceFlowError, SCOPE, scope};
use atlas_github::transport::TransportError;
use support::{Stub, ok};

fn code() -> DeviceCode {
    DeviceCode {
        device_code: "dev123".into(),
        user_code: "WDJB-MJHT".into(),
        verification_url: "https://acme.ghe.com/login/device".into(),
        interval: 5,
        expires_in: 900,
    }
}

type Seen = Arc<Mutex<Vec<u64>>>;

fn waits() -> (Seen, impl Fn(Duration, &CancelToken)) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    (seen, move |wait: Duration, _: &CancelToken| log.lock().unwrap().push(wait.as_secs()))
}

fn body(request: &atlas_github::Request) -> String {
    String::from_utf8(request.body.clone().unwrap()).unwrap()
}

#[test]
fn start_asks_the_host_for_a_code_with_the_scopes() {
    let stub = Stub::new(|_, _| {
        ok(
            r#"{"device_code":"dev123","user_code":"WDJB-MJHT","verification_uri":"https://acme.ghe.com/login/device","expires_in":900,"interval":5}"#,
        )
    });
    let endpoints = Endpoints::new("acme.ghe.com", None);
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "Iv1.abc", transport: &stub };
    assert_eq!(flow.start(SCOPE, &CancelToken::new()), Ok(code()));
    let request = &stub.requests()[0];
    assert_eq!((request.method.as_str(), request.url.as_str()), ("POST", "https://acme.ghe.com/login/device/code"));
    assert_eq!(body(request), "client_id=Iv1.abc&scope=repo%20read:org");
    assert_eq!(request.header("accept"), Some("application/json"));
    assert_eq!(request.header("content-type"), Some("application/x-www-form-urlencoded"));
}

#[test]
fn a_code_without_times_gets_the_usual_ones_and_a_code_without_the_code_is_refused() {
    let stub = Stub::new(|_, call| {
        if call == 1 {
            ok(r#"{"device_code":"d","user_code":"U","verification_uri":"https://h/login/device"}"#)
        } else {
            ok(r#"{"user_code":"U"}"#)
        }
    });
    let endpoints = Endpoints::new("h", None);
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &stub };
    let got = flow.start(SCOPE, &CancelToken::new()).unwrap();
    assert_eq!((got.interval, got.expires_in), (5, 900));
    assert_eq!(
        flow.start(SCOPE, &CancelToken::new()),
        Err(DeviceFlowError::Failed("GitHub did not return a sign-in code".into()))
    );
}

#[test]
fn polling_waits_then_slows_down_then_returns_the_token() {
    let stub = Stub::new(|_, call| match call {
        1 => ok(r#"{"error":"authorization_pending"}"#),
        2 => ok(r#"{"error":"slow_down","interval":10}"#),
        _ => ok(r#"{"access_token":"gho_abc","token_type":"bearer","scope":"repo"}"#),
    });
    let endpoints = Endpoints::new("acme.ghe.com", None);
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "Iv1.abc", transport: &stub };
    let (seen, wait) = waits();
    assert_eq!(flow.token(&code(), &CancelToken::new(), wait), Ok("gho_abc".to_string()));
    assert_eq!(*seen.lock().unwrap(), vec![5, 5, 10]);
    let last = stub.requests().pop().unwrap();
    assert_eq!(last.url, "https://acme.ghe.com/login/oauth/access_token");
    assert_eq!(
        body(&last),
        "client_id=Iv1.abc&device_code=dev123&grant_type=urn:ietf:params:oauth:grant-type:device_code"
    );
}

#[test]
fn a_slow_down_without_a_time_adds_five_seconds() {
    let stub =
        Stub::new(|_, call| if call == 1 { ok(r#"{"error":"slow_down"}"#) } else { ok(r#"{"access_token":"t"}"#) });
    let endpoints = Endpoints::new("h", None);
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &stub };
    let (seen, wait) = waits();
    flow.token(&code(), &CancelToken::new(), wait).unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![5, 10]);
}

#[test]
fn a_refusal_ends_the_polling() {
    for (error, expected) in [
        ("access_denied", DeviceFlowError::Denied),
        ("expired_token", DeviceFlowError::Expired),
        ("device_flow_disabled", DeviceFlowError::NotEnabled),
    ] {
        let stub = Stub::new(move |_, _| ok(&format!(r#"{{"error":"{error}"}}"#)));
        let endpoints = Endpoints::new("h", None);
        let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &stub };
        assert_eq!(flow.token(&code(), &CancelToken::new(), |_, _| {}), Err(expected), "{error}");
        assert_eq!(stub.requests().len(), 1);
    }
}

#[test]
fn another_error_says_what_github_said() {
    let stub = Stub::new(|_, _| {
        ok(r#"{"error":"incorrect_client_credentials","error_description":"The client_id is not valid"}"#)
    });
    let endpoints = Endpoints::new("h", None);
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &stub };
    assert_eq!(
        flow.start(SCOPE, &CancelToken::new()),
        Err(DeviceFlowError::Failed("The client_id is not valid".into()))
    );
}

#[test]
fn a_code_that_is_never_approved_expires_after_the_time_it_lives() {
    let stub = Stub::new(|_, _| ok(r#"{"error":"authorization_pending"}"#));
    let endpoints = Endpoints::new("h", None);
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &stub };
    let short = DeviceCode { expires_in: 12, ..code() };
    assert_eq!(flow.token(&short, &CancelToken::new(), |_, _| {}), Err(DeviceFlowError::Expired));
    assert_eq!(stub.requests().len(), 3);
}

#[test]
fn a_cancel_during_the_wait_ends_the_polling_without_asking() {
    let stub = Stub::new(|_, _| ok(r#"{"error":"authorization_pending"}"#));
    let endpoints = Endpoints::new("h", None);
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &stub };
    let cancel = CancelToken::new();
    let result = flow.token(&code(), &cancel, |_, cancel| cancel.cancel());
    assert_eq!(result, Err(DeviceFlowError::Cancelled));
    assert!(stub.requests().is_empty());
}

#[test]
fn a_network_failure_and_an_answer_that_is_not_json_are_told_apart() {
    let endpoints = Endpoints::new("h", None);
    let down = Stub::new(|_, _| Err(TransportError::Failed("connection refused".into())));
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &down };
    assert_eq!(
        flow.start(SCOPE, &CancelToken::new()),
        Err(DeviceFlowError::Failed("Network error: connection refused".into()))
    );
    let page = Stub::new(|_, _| support::answer(502, "<html>Bad gateway</html>", &[]));
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &page };
    assert_eq!(flow.start(SCOPE, &CancelToken::new()), Err(DeviceFlowError::Failed("GitHub returned 502".into())));
    let gone = Stub::new(|_, _| Err(TransportError::Cancelled));
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &gone };
    assert_eq!(flow.start(SCOPE, &CancelToken::new()), Err(DeviceFlowError::Cancelled));
}

#[test]
fn a_stand_in_base_keeps_the_sign_in_on_the_stand_in() {
    let stub = Stub::new(|_, _| {
        ok(r#"{"device_code":"d","user_code":"U","verification_uri":"http://127.0.0.1:1/login/device"}"#)
    });
    let endpoints = Endpoints::new("github.com", Some("http://127.0.0.1:1/"));
    let flow = DeviceFlow { endpoints: &endpoints, client_id: "id", transport: &stub };
    flow.start(SCOPE, &CancelToken::new()).unwrap();
    assert_eq!(stub.requests()[0].url, "http://127.0.0.1:1/login/device/code");
}

#[test]
fn the_project_scope_is_asked_for_only_when_the_person_turned_it_on() {
    assert_eq!(scope(false), SCOPE);
    assert_eq!(scope(true), "repo read:org project");
    assert!(!SCOPE.contains("project"), "the default token stays as small as it was");
}
