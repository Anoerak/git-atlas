//! Where the API of a GitHub host lives. github.com and GitHub Enterprise Cloud with data residency (`<tenant>.ghe.com`) serve it from
//! `api.<host>`; a self-hosted Enterprise Server serves it under `/api` on the host itself.

pub const DOT_COM: &str = "github.com";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoints {
    pub host: String,
    pub graphql: String,
    pub rest: String,
    /// Where the sign-in endpoints live: the host itself, also for the `api.<host>` ones.
    pub login: String,
}

/// Accepts a bare host or a URL such as `https://acme.ghe.com/`.
pub fn normalize_host(input: &str) -> String {
    let text = input.trim();
    let text = match text.find("://") {
        Some(at) if is_scheme(&text[..at]) => &text[at + 3..],
        _ => text,
    };
    text.split('/').next().unwrap_or("").to_lowercase()
}

fn is_scheme(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
}

impl Endpoints {
    /// `base` replaces the real API, for tests and a local stand-in server: GraphQL at `<base>/graphql`, REST at `<base>`.
    pub fn new(host: &str, base: Option<&str>) -> Self {
        let host = match normalize_host(host) {
            empty if empty.is_empty() => DOT_COM.to_string(),
            host => host,
        };
        if let Some(base) = base {
            let base = base.trim_end_matches('/');
            return Self { host, graphql: format!("{base}/graphql"), rest: base.to_string(), login: base.to_string() };
        }
        let login = format!("https://{host}");
        let (graphql, rest) = if host == DOT_COM {
            ("https://api.github.com/graphql".to_string(), "https://api.github.com".to_string())
        } else if host.ends_with(".ghe.com") {
            (format!("https://api.{host}/graphql"), format!("https://api.{host}"))
        } else {
            (format!("https://{host}/api/graphql"), format!("https://{host}/api/v3"))
        };
        Self { host, graphql, rest, login }
    }

    /// The page that lists a person's classic tokens, where each can be authorised for an organisation's single sign-on.
    pub fn tokens_page(&self) -> String {
        format!("https://{}/settings/tokens", self.host)
    }

    /// The page where a classic token with the scopes the app reads is created.
    pub fn new_token_page(&self) -> String {
        self.new_token_page_for(false)
    }

    /// The same, with the scope for projects ticked when the person asked for it.
    pub fn new_token_page_for(&self, projects: bool) -> String {
        let scopes = if projects { "repo,read:org,project" } else { "repo,read:org" };
        format!("https://{}/settings/tokens/new?scopes={scopes}&description=Git%20Atlas", self.host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_is_read_from_a_bare_name_or_a_url() {
        assert_eq!(normalize_host("github.com"), "github.com");
        assert_eq!(normalize_host(" HTTPS://Acme.GHE.com/path "), "acme.ghe.com");
        assert_eq!(normalize_host("ssh://git@host.example/x"), "git@host.example");
        assert_eq!(normalize_host("not a scheme://x"), "not a scheme:");
        assert_eq!(normalize_host(""), "");
    }

    #[test]
    fn the_api_lives_where_the_kind_of_host_says() {
        let dot = Endpoints::new("", None);
        assert_eq!(
            (dot.graphql.as_str(), dot.rest.as_str(), dot.login.as_str()),
            ("https://api.github.com/graphql", "https://api.github.com", "https://github.com")
        );
        let tenant = Endpoints::new("https://Acme.GHE.com/", None);
        assert_eq!(
            (tenant.graphql.as_str(), tenant.rest.as_str()),
            ("https://api.acme.ghe.com/graphql", "https://api.acme.ghe.com")
        );
        let server = Endpoints::new("git.corp.example", None);
        assert_eq!(
            (server.graphql.as_str(), server.rest.as_str()),
            ("https://git.corp.example/api/graphql", "https://git.corp.example/api/v3")
        );
    }

    #[test]
    fn a_base_replaces_the_real_api() {
        let local = Endpoints::new("github.com", Some("http://127.0.0.1:9/"));
        assert_eq!(
            (local.graphql.as_str(), local.rest.as_str(), local.login.as_str()),
            ("http://127.0.0.1:9/graphql", "http://127.0.0.1:9", "http://127.0.0.1:9")
        );
        assert_eq!(local.tokens_page(), "https://github.com/settings/tokens");
        assert!(local.new_token_page().ends_with("scopes=repo,read:org&description=Git%20Atlas"));
        assert!(local.new_token_page_for(true).ends_with("scopes=repo,read:org,project&description=Git%20Atlas"));
    }
}
