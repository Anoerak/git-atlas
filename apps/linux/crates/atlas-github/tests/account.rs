mod support;

use atlas_github::account::{Account, Restored, restore, sign_in, sign_out};
use atlas_github::{Client, Endpoints, MemoryTokenStore, TokenStore, TokenStoreError};
use support::{NOW, Stub, Waits, answer, ok};

const WHO: &str = r#"{"login":"mira-k","name":"Mira K","avatar_url":null,"email":null}"#;

fn maker<'a>(stub: &'a Stub, waits: &'a Waits) -> impl Fn(&str, String) -> Client + 'a {
    move |host, token| {
        let waits = waits.clone();
        Client::new(Endpoints::new(host, None), Box::new(stub.clone()), move || Some(token.clone()))
            .with_clock(|| NOW)
            .with_sleep(move |wait, _| waits.push(wait.as_secs_f64()))
    }
}

fn used(stub: &Stub) -> Vec<(String, Option<String>)> {
    stub.requests()
        .iter()
        .map(|request| (request.url.clone(), request.header("authorization").map(str::to_string)))
        .collect()
}

struct Refusing;

impl TokenStore for Refusing {
    fn read(&self, _: &str) -> Result<Option<String>, TokenStoreError> {
        Err(TokenStoreError("the keyring is locked".into()))
    }
    fn save(&self, _: &str, _: &str) -> Result<(), TokenStoreError> {
        Err(TokenStoreError("the keyring is locked".into()))
    }
    fn delete(&self, _: &str) -> Result<(), TokenStoreError> {
        Err(TokenStoreError("the keyring is locked".into()))
    }
}

#[test]
fn a_good_token_is_checked_with_the_host_it_was_typed_for_and_then_kept() {
    let (stub, waits, store) = (Stub::new(|_, _| ok(WHO)), Waits::default(), MemoryTokenStore::new());
    let account = sign_in(&store, &maker(&stub, &waits), "  https://GHE.example.com/ ", "  made-up-token \n").unwrap();
    assert_eq!((account.host.as_str(), account.info.login.as_str()), ("ghe.example.com", "mira-k"));
    assert_eq!(
        used(&stub),
        [("https://ghe.example.com/api/v3/user".to_string(), Some("bearer made-up-token".to_string()))]
    );
    assert_eq!(store.read("ghe.example.com"), Ok(Some("made-up-token".into())));
}

#[test]
fn no_host_means_github_dot_com() {
    let (stub, waits, store) = (Stub::new(|_, _| ok(WHO)), Waits::default(), MemoryTokenStore::new());
    let account = sign_in(&store, &maker(&stub, &waits), "", "made-up-token").unwrap();
    assert_eq!(account.host, "github.com");
    assert_eq!(used(&stub)[0].0, "https://api.github.com/user");
}

#[test]
fn an_empty_token_asks_for_one_and_sends_nothing() {
    let (stub, waits, store) = (Stub::new(|_, _| ok(WHO)), Waits::default(), MemoryTokenStore::new());
    assert_eq!(sign_in(&store, &maker(&stub, &waits), "github.com", "  \n"), Err("Paste a token first.".into()));
    assert!(stub.requests().is_empty());
}

#[test]
fn a_rejected_token_is_not_kept_and_the_message_says_so() {
    let (stub, waits, store) = (
        Stub::new(|_, _| answer(401, r#"{"message":"Bad credentials"}"#, &[])),
        Waits::default(),
        MemoryTokenStore::new(),
    );
    assert_eq!(
        sign_in(&store, &maker(&stub, &waits), "github.com", "made-up-token"),
        Err("GitHub rejected the sign-in token".into())
    );
    assert_eq!(store.read("github.com"), Ok(None));
    assert_eq!(stub.requests().len(), 1, "a rejection is not retried");
}

#[test]
fn a_token_the_keyring_refuses_is_reported_with_the_keyrings_words_and_not_with_the_token() {
    let (stub, waits) = (Stub::new(|_, _| ok(WHO)), Waits::default());
    let message = sign_in(&Refusing, &maker(&stub, &waits), "github.com", "made-up-token").unwrap_err();
    assert_eq!(message, "The Secret Service refused the token: the keyring is locked");
    assert!(!message.contains("made-up"));
}

#[test]
fn a_saved_token_signs_in_at_start_without_anything_typed() {
    let (stub, waits, store) = (Stub::new(|_, _| ok(WHO)), Waits::default(), MemoryTokenStore::new());
    store.save("github.com", "saved-made-up-token").unwrap();
    let Restored::SignedIn(Account { host, info }) = restore(&store, &maker(&stub, &waits), "") else {
        panic!("not signed in")
    };
    assert_eq!((host.as_str(), info.login.as_str()), ("github.com", "mira-k"));
    assert_eq!(used(&stub)[0].1.as_deref(), Some("bearer saved-made-up-token"));
}

#[test]
fn with_no_saved_token_nothing_is_asked_of_github() {
    let (stub, waits, store) = (Stub::new(|_, _| ok(WHO)), Waits::default(), MemoryTokenStore::new());
    assert_eq!(restore(&store, &maker(&stub, &waits), "github.com"), Restored::SignedOut(None));
    assert!(stub.requests().is_empty());
}

#[test]
fn a_saved_token_that_github_rejects_is_removed() {
    let (stub, waits, store) = (Stub::new(|_, _| answer(401, "{}", &[])), Waits::default(), MemoryTokenStore::new());
    store.save("github.com", "old-made-up-token").unwrap();
    let Restored::SignedOut(Some(message)) = restore(&store, &maker(&stub, &waits), "github.com") else {
        panic!("still signed in")
    };
    assert_eq!(message, "GitHub rejected the saved token. Create a new one and sign in again.");
    assert_eq!(store.read("github.com"), Ok(None));
}

#[test]
fn a_saved_token_stays_when_github_cannot_be_reached() {
    let (stub, waits, store) =
        (Stub::new(|_, _| answer(502, "bad gateway", &[])), Waits::default(), MemoryTokenStore::new());
    store.save("github.com", "kept-made-up-token").unwrap();
    let Restored::SignedOut(Some(message)) = restore(&store, &maker(&stub, &waits), "github.com") else {
        panic!("signed in")
    };
    assert!(
        message.starts_with("Could not reach GitHub: ") && message.ends_with("The saved token is kept."),
        "{message}"
    );
    assert_eq!(store.read("github.com"), Ok(Some("kept-made-up-token".into())));
}

#[test]
fn a_keyring_that_cannot_be_read_is_told_apart_from_no_token() {
    let (stub, waits) = (Stub::new(|_, _| ok(WHO)), Waits::default());
    assert_eq!(
        restore(&Refusing, &maker(&stub, &waits), "github.com"),
        Restored::SignedOut(Some("The Secret Service could not be read: the keyring is locked".into()))
    );
    assert!(stub.requests().is_empty());
}

#[test]
fn signing_out_removes_the_token_of_that_host_only() {
    let store = MemoryTokenStore::new();
    store.save("github.com", "one").unwrap();
    store.save("ghe.example.com", "two").unwrap();
    sign_out(&store, "github.com").unwrap();
    assert_eq!((store.read("github.com"), store.read("ghe.example.com")), (Ok(None), Ok(Some("two".into()))));
}
