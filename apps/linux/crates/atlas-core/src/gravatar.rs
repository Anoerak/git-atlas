// Port of the picture lookup in avatar.swift: the address of a picture, from the key a graph row carries.

use crate::avatar_key::GITHUB_KEY_PREFIX;

pub const GRAVATAR_BASE: &str = "https://gravatar.com/avatar/";
pub const GITHUB_PICTURE_BASE: &str = "https://avatars.githubusercontent.com/u/";

/// `d=404` makes "no picture" an error instead of a default image. None when `hash` is not a SHA-256, so that nothing but hex
/// digits ever reaches the address (the Swift port only checks that it is not empty).
pub fn gravatar_url(hash: &str, size: u32, base: &str) -> Option<String> {
    let is_hash = hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit());
    is_hash.then(|| format!("{base}{hash}?s={size}&d=404"))
}

/// Where the picture for a key is: GitHub for the account of a noreply address, else Gravatar. Only digits reach GitHub's address.
pub fn author_picture_url(key: &str, size: u32, gravatar: &str, github: &str) -> Option<String> {
    let Some(account) = key.strip_prefix(GITHUB_KEY_PREFIX) else { return gravatar_url(key, size, gravatar) };
    let digits = !account.is_empty() && account.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| format!("{github}{account}?s={size}"))
}

/// A debug build may send the lookups to a stand-in server on this machine instead of Gravatar and GitHub. Only plain http to the machine
/// itself qualifies, so the override can never point a lookup at another host. The result always ends with a slash.
pub fn loopback_base(text: &str) -> Option<String> {
    let rest = text.strip_prefix("http://")?;
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    if path.contains(['?', '#']) || authority.contains('@') {
        return None;
    }
    let (host, port) = match authority.strip_prefix('[') {
        Some(inner) => {
            let (host, tail) = inner.split_once(']')?;
            (format!("[{host}]"), tail.strip_prefix(':'))
        }
        None => match authority.split_once(':') {
            Some((host, port)) => (host.to_string(), Some(port)),
            None => (authority.to_string(), None),
        },
    };
    if !matches!(host.as_str(), "127.0.0.1" | "localhost" | "[::1]") {
        return None;
    }
    if port.is_some_and(|port| port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit())) {
        return None;
    }
    let path = path.trim_end_matches('/');
    Some(if path.is_empty() { format!("http://{authority}/") } else { format!("http://{authority}/{path}/") })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "b4c1a2f0e9d8c7b6a5948372615049382716f5e4d3c2b1a09f8e7d6c5b4a3921";

    #[test]
    fn a_github_key_asks_github_and_a_hash_asks_gravatar() {
        let url = |key| author_picture_url(key, 54, GRAVATAR_BASE, GITHUB_PICTURE_BASE);
        assert_eq!(url("github:583231").as_deref(), Some("https://avatars.githubusercontent.com/u/583231?s=54"));
        assert_eq!(url(HASH), gravatar_url(HASH, 54, GRAVATAR_BASE));
        for bad in ["github:", "github:12/../x", "github:12?s=9", "", "nonsense"] {
            assert_eq!(url(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_address_carries_the_hash_the_size_and_the_404_default() {
        assert_eq!(
            gravatar_url(HASH, 54, GRAVATAR_BASE).as_deref(),
            Some(&*format!("https://gravatar.com/avatar/{HASH}?s=54&d=404"))
        );
    }

    #[test]
    fn a_key_that_is_not_a_sha256_gets_no_address() {
        assert_eq!(gravatar_url("", 54, GRAVATAR_BASE), None);
        assert_eq!(gravatar_url(&HASH[..63], 54, GRAVATAR_BASE), None);
        assert_eq!(gravatar_url(&format!("{HASH}0"), 54, GRAVATAR_BASE), None);
        assert_eq!(gravatar_url(&format!("{}/../x", &HASH[..56]), 54, GRAVATAR_BASE), None);
        assert_eq!(gravatar_url(&HASH.replace('b', "g"), 54, GRAVATAR_BASE), None);
    }

    #[test]
    fn only_plain_http_to_this_machine_is_a_stand_in_base() {
        assert_eq!(loopback_base("http://127.0.0.1:8099/").as_deref(), Some("http://127.0.0.1:8099/"));
        assert_eq!(loopback_base("http://127.0.0.1:8099").as_deref(), Some("http://127.0.0.1:8099/"));
        assert_eq!(loopback_base("http://localhost:8099/avatar/").as_deref(), Some("http://localhost:8099/avatar/"));
        assert_eq!(loopback_base("http://localhost/avatar").as_deref(), Some("http://localhost/avatar/"));
        assert_eq!(loopback_base("http://[::1]:8099/").as_deref(), Some("http://[::1]:8099/"));
    }

    #[test]
    fn a_stand_in_base_that_could_reach_another_host_is_refused() {
        for text in [
            "https://127.0.0.1:8099/",
            "http://gravatar.com/avatar/",
            "http://127.0.0.1.evil.example/",
            "http://localhost.evil.example:80/",
            "http://127.0.0.1@evil.example/",
            "http://evil.example@127.0.0.1/",
            "http://127.0.0.1:80x/",
            "http://127.0.0.1:/",
            "http://127.0.0.1:8099/?next=http://evil.example",
            "http://127.0.0.1:8099/#x",
            "http://[::1/",
            "http://[::2]:8099/",
            "",
            "ftp://127.0.0.1/",
        ] {
            assert_eq!(loopback_base(text), None, "{text}");
        }
    }
}
