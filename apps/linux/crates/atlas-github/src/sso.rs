/// The `X-GitHub-SSO` header is `required; url=https://<host>/orgs/<org>/sso?authorization_request=...` when a token must be authorised
/// for an organisation, and `partial-results; organizations=1,2` when some results were left out. Only an https link is followed.
pub fn sso_authorize_url(header: Option<&str>) -> Option<String> {
    let header = header.filter(|text| text.starts_with("required"))?;
    let rest = &header[header.find("url=")? + 4..];
    let text = rest.split(';').next().unwrap_or("").trim();
    let host = text.strip_prefix("https://")?.split(['/', '?', '#']).next()?;
    (!host.is_empty() && !text.contains(char::is_whitespace)).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_required_header_with_an_https_link_gives_a_url() {
        let required = "required; url=https://github.com/orgs/acme/sso?authorization_request=abc";
        assert_eq!(
            sso_authorize_url(Some(required)).as_deref(),
            Some("https://github.com/orgs/acme/sso?authorization_request=abc")
        );
        assert_eq!(
            sso_authorize_url(Some("required; url=https://example.invalid; other=1")).as_deref(),
            Some("https://example.invalid")
        );
        assert_eq!(sso_authorize_url(Some("partial-results; organizations=1,2")), None);
        assert_eq!(sso_authorize_url(Some("required; url=http://github.com/orgs/acme/sso")), None);
        assert_eq!(sso_authorize_url(Some("required; url=javascript:alert(1)")), None);
        assert_eq!(sso_authorize_url(Some("required; url=https:///nohost")), None);
        assert_eq!(sso_authorize_url(Some("required")), None);
        assert_eq!(sso_authorize_url(None), None);
    }
}
