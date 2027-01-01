// Port of avatar-key.swift: what a commit author's picture is looked up by. Gravatar takes the SHA-256 of the trimmed,
// lower-cased address, so the address itself never leaves the machine. Nothing can be registered there for the noreply address
// GitHub puts on commits, so for that one the key is the account number in it.

use crate::sha256::sha256_hex;

pub const GITHUB_KEY_PREFIX: &str = "github:";

pub fn avatar_key(email: &str) -> String {
    let normalised = email.trim().to_lowercase();
    if !normalised.contains('@') {
        return String::new();
    }
    match noreply_account(&normalised) {
        Some(account) => format!("{GITHUB_KEY_PREFIX}{account}"),
        None => sha256_hex(normalised.as_bytes()),
    }
}

// `ID+login@users.noreply.github.com`. The older form without a number would need a request to GitHub's API.
fn noreply_account(address: &str) -> Option<&str> {
    let (user, host) = address.split_once('@')?;
    let (number, _) = user.split_once('+')?;
    let digits = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
    (host == "users.noreply.github.com" && digits).then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_ignores_case_and_surrounding_space_and_an_address_without_at_has_none() {
        assert_eq!(avatar_key("  Ada@Example.com\n"), avatar_key("ada@example.com"));
        assert_eq!(avatar_key("ada@example.com").len(), 64);
        assert_eq!(avatar_key("not an address"), "");
        assert_eq!(avatar_key(""), "");
    }

    #[test]
    fn a_numbered_github_noreply_address_is_keyed_by_its_account() {
        assert_eq!(avatar_key(" 583231+Octocat@Users.NoReply.GitHub.com "), "github:583231");
        for other in [
            "octocat@users.noreply.github.com",
            "+octocat@users.noreply.github.com",
            "58a+octocat@users.noreply.github.com",
            "583231+octocat@users.noreply.github.com.example.com",
            "583231+octocat@example.com",
            "583231+octocat@users.noreply.github.com@example.com",
        ] {
            assert_eq!(avatar_key(other).len(), 64, "{other}");
        }
    }
}
