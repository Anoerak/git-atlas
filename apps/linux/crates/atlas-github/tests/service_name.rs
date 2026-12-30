//! The name of the signed-in service is process wide, so this is the only test that sets it: it has a binary of its own.

use atlas_github::error::GitHubError;
use atlas_github::hosts::{service, set_service};

#[test]
fn the_words_of_an_error_follow_the_host_that_was_set() {
    assert_eq!(service(), "GitHub", "GitHub before anything is set");
    assert_eq!(GitHubError::Rejected.message(), "GitHub rejected the sign-in token");
    set_service("ghe.example.com");
    assert_eq!(service(), "ghe.example.com");
    assert_eq!(GitHubError::NotSignedIn.message(), "Not signed in to ghe.example.com");
    assert_eq!(GitHubError::RateLimited { retry_at: 0 }.message(), "ghe.example.com rate limit reached");
    set_service("");
    assert_eq!(service(), "GitHub", "an empty host is github.com again");
}
