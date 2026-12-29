//! The `gitatlas://` links that something outside the window (a widget, a control, a script) uses to open a page or a repository.
//! Port of `handle(_ url:)` in app-model+url.swift: the same routes and the same refusals. Anything may open a link, so this only
//! reads one; whether a path is a repository that is open is for the app to say.

use crate::notice_plan::Target;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// `gitatlas://pulls`: the pull requests that need you.
    Pulls,
    /// `gitatlas://inbox`
    Inbox,
    /// `gitatlas://pull?url=`: one pull request, by its address on the host.
    Pull(String),
    /// `gitatlas://changes?path=`, `graph?path=` and `editor?path=`: a repository by its folder.
    Changes(String),
    Graph(String),
    Editor(String),
    /// `gitatlas://fetch-all`
    FetchAll,
    /// Any other route: a window is shown and nothing else happens.
    Window,
}

/// What a link asks for. None when it is not ours, or is refused: a pull request that is not an address of a pull request, an
/// escape that is not an escape, or an editor link with no folder.
pub fn parse(uri: &str) -> Option<Link> {
    let (scheme, rest) = uri.split_once(':')?;
    if !scheme.eq_ignore_ascii_case("gitatlas") {
        return None;
    }
    // The route is the host of `gitatlas://route`; a link without the two slashes has none and is ignored, as on macOS.
    let rest = rest.strip_prefix("//")?;
    let (before_fragment, _) = rest.split_once('#').unwrap_or((rest, ""));
    let (route_and_path, query) = before_fragment.split_once('?').unwrap_or((before_fragment, ""));
    let route = route_and_path.split('/').next().unwrap_or("");
    if route.is_empty() {
        return None;
    }
    let value = |key: &str| -> Option<Option<String>> {
        for pair in query.split('&') {
            let (name, raw) = pair.split_once('=').unwrap_or((pair, ""));
            if percent_decode(name).as_deref() == Some(key) {
                // The first one counts; one that cannot be read is a refusal, not a missing value.
                return Some(percent_decode(raw));
            }
        }
        None
    };
    let folder = || -> Option<String> {
        match value("path") {
            Some(Some(path)) => Some(path),
            Some(None) => None,
            None => Some(String::new()),
        }
    };
    Some(match route {
        "pulls" => Link::Pulls,
        "inbox" => Link::Inbox,
        "pull" => Link::Pull(value("url").flatten().filter(|url| is_pull_address(url))?),
        "changes" => Link::Changes(folder()?),
        "graph" => Link::Graph(folder()?),
        "editor" => Link::Editor(Some(folder()?).filter(|path| !path.is_empty())?),
        "fetch-all" => Link::FetchAll,
        _ => Link::Window,
    })
}

/// The address of a pull request on a host: http or https, and a path of the shape `/owner/repo/pull/<number>`. The macOS app takes
/// any http or https address; here the shape is asked for too, because an address that is not one of a pull request would only send
/// the browser somewhere a page chose.
pub fn is_pull_address(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else { return false };
    let Some((host, path)) = rest.split_once('/') else { return false };
    if host.is_empty() || host.contains(['@', ' ', '\\']) {
        return false;
    }
    let path = path.split(['?', '#']).next().unwrap_or("");
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    matches!(parts.as_slice(), [owner, repo, "pull", number]
        if !owner.is_empty() && !repo.is_empty() && !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
}

impl Link {
    /// The same request as a click on a notice makes, for the links that open something the notices open too.
    pub fn target(&self) -> Option<Target> {
        match self {
            Self::Pull(url) => Some(Target::Pull(url.clone())),
            Self::Changes(path) => Some(Target::Changes(path.clone())),
            Self::Graph(path) => Some(Target::Graph(path.clone())),
            Self::Editor(path) => Some(Target::Editor(path.clone())),
            Self::Pulls | Self::Inbox | Self::FetchAll | Self::Window => None,
        }
    }
}

// `%XX` as the byte it stands for. None for a lone `%`, a bad digit, or bytes that are not UTF-8. A `+` stays a plus.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes.get(index + 1..index + 3)?;
            let digit = |byte: u8| (byte as char).to_digit(16);
            out.push((digit(hex[0])? * 16 + digit(hex[1])?) as u8);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pull(url: &str) -> Option<Link> {
        Some(Link::Pull(url.to_string()))
    }

    #[test]
    fn the_routes_of_the_macos_app_are_read() {
        assert_eq!(parse("gitatlas://pulls"), Some(Link::Pulls));
        assert_eq!(parse("gitatlas://inbox"), Some(Link::Inbox));
        assert_eq!(parse("gitatlas://fetch-all"), Some(Link::FetchAll));
        assert_eq!(
            parse("gitatlas://graph?path=%2Fhome%2Fana%2Fwork%2Fapp"),
            Some(Link::Graph("/home/ana/work/app".into()))
        );
        assert_eq!(parse("gitatlas://changes?path=/srv/repo"), Some(Link::Changes("/srv/repo".into())));
        assert_eq!(parse("gitatlas://editor?path=%2Fsrv%2Frepo"), Some(Link::Editor("/srv/repo".into())));
        assert_eq!(
            parse("gitatlas://pull?url=https%3A%2F%2Fgithub.com%2Facme%2Fapp%2Fpull%2F12"),
            pull("https://github.com/acme/app/pull/12")
        );
    }

    #[test]
    fn a_path_is_decoded_whole_with_spaces_accents_and_a_percent() {
        assert_eq!(
            parse("gitatlas://graph?path=%2Ftmp%2Fmy%20repo%2Fcaf%C3%A9%2F100%25"),
            Some(Link::Graph("/tmp/my repo/café/100%".into()))
        );
        assert_eq!(parse("gitatlas://graph?path=/tmp/a+b"), Some(Link::Graph("/tmp/a+b".into())), "a plus is a plus");
    }

    #[test]
    fn the_first_value_counts_and_other_parameters_and_a_fragment_are_ignored() {
        assert_eq!(parse("gitatlas://graph?x=1&path=%2Fa&path=%2Fb#top"), Some(Link::Graph("/a".into())));
        assert_eq!(
            parse("gitatlas://graph?path=%2Fa#top"),
            Some(Link::Graph("/a".into())),
            "a fragment is not part of the value"
        );
        assert_eq!(parse("gitatlas://pulls#top"), Some(Link::Pulls));
        assert_eq!(parse("gitatlas://pulls?path=/a"), Some(Link::Pulls));
        assert_eq!(parse("gitatlas://pulls/extra/segments"), Some(Link::Pulls), "the route is the first segment");
    }

    #[test]
    fn what_is_not_ours_or_has_no_route_is_ignored_and_an_unknown_route_shows_a_window() {
        assert_eq!(parse("https://example.com/pulls"), None);
        assert_eq!(parse("gitatlas:pulls"), None, "no slashes, no route");
        assert_eq!(parse("gitatlas://"), None);
        assert_eq!(parse("gitatlas:///pulls"), None);
        assert_eq!(parse("not a link"), None);
        assert_eq!(parse("GITATLAS://pulls"), Some(Link::Pulls), "a scheme is not case sensitive");
        assert_eq!(parse("gitatlas://settings"), Some(Link::Window));
        assert_eq!(parse("gitatlas://Pulls"), Some(Link::Window), "a route is exact, as on macOS");
    }

    #[test]
    fn a_folder_link_without_a_path_still_shows_a_window_but_an_editor_link_does_nothing() {
        assert_eq!(parse("gitatlas://graph"), Some(Link::Graph(String::new())));
        assert_eq!(parse("gitatlas://changes?path="), Some(Link::Changes(String::new())));
        assert_eq!(parse("gitatlas://editor"), None);
        assert_eq!(parse("gitatlas://editor?path="), None);
    }

    #[test]
    fn a_bad_escape_refuses_the_link() {
        assert_eq!(parse("gitatlas://graph?path=%2"), None);
        assert_eq!(parse("gitatlas://graph?path=%zz"), None);
        assert_eq!(parse("gitatlas://graph?path=%FF%FE"), None, "not text");
        assert_eq!(parse("gitatlas://pull?url=%"), None);
    }

    #[test]
    fn only_the_address_of_a_pull_request_is_taken_for_a_pull_link() {
        let ok = |url: &str| parse(&format!("gitatlas://pull?url={}", url.replace('/', "%2F").replace(':', "%3A")));
        assert!(ok("https://github.com/acme/app/pull/7").is_some());
        assert!(ok("http://ghe.example.com/acme/app/pull/7/").is_some(), "http, another host, a closing slash");
        assert!(ok("https://github.com/acme/app/pull/7?x=1").is_some());
        for refused in [
            "https://evil.example/",
            "https://github.com/acme/app",
            "https://github.com/acme/app/issues/7",
            "https://github.com/acme/app/pull/seven",
            "https://github.com/acme/app/pull/",
            "https://github.com/acme/app/pull/7/files",
            "https://github.com//app/pull/7",
            "https:///acme/app/pull/7",
            "ftp://github.com/acme/app/pull/7",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "https://user@github.com/acme/app/pull/7",
        ] {
            assert_eq!(ok(refused), None, "{refused} is not the address of a pull request");
        }
        assert_eq!(parse("gitatlas://pull"), None);
    }

    #[test]
    fn the_links_that_open_what_a_notice_opens_say_so() {
        assert_eq!(parse("gitatlas://pulls").and_then(|link| link.target()), None);
        assert_eq!(parse("gitatlas://graph?path=/a").and_then(|link| link.target()), Some(Target::Graph("/a".into())));
        assert_eq!(
            parse("gitatlas://changes?path=/a").and_then(|link| link.target()),
            Some(Target::Changes("/a".into()))
        );
        assert_eq!(
            parse("gitatlas://editor?path=/a").and_then(|link| link.target()),
            Some(Target::Editor("/a".into()))
        );
        assert_eq!(
            parse("gitatlas://pull?url=https%3A%2F%2Fgithub.com%2Fa%2Fb%2Fpull%2F1").and_then(|link| link.target()),
            Some(Target::Pull("https://github.com/a/b/pull/1".into()))
        );
    }
}
