use serde_json::Value;

use crate::transport::Headers;

#[derive(Debug, Clone, PartialEq)]
pub struct RestPage {
    pub body: Value,
    pub headers: Headers,
    /// Absolute URL of the next page, when GitHub sent one.
    pub next: Option<String>,
    pub not_modified: bool,
}

/// The `rel="next"` link of a `Link` header.
pub fn next_link(header: Option<&str>) -> Option<String> {
    header?.split(',').find_map(|part| {
        if !part.contains("rel=\"next\"") {
            return None;
        }
        let (open, close) = (part.find('<')?, part.find('>')?);
        (open < close).then(|| part[open + 1..close].to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_page_is_the_link_marked_next() {
        let both = "<https://api.github.com/n?page=2>; rel=\"next\", <https://api.github.com/n?page=9>; rel=\"last\"";
        assert_eq!(next_link(Some(both)).as_deref(), Some("https://api.github.com/n?page=2"));
        let reversed =
            "<https://api.github.com/n?page=1>; rel=\"prev\", <https://api.github.com/n?page=3>; rel=\"next\"";
        assert_eq!(next_link(Some(reversed)).as_deref(), Some("https://api.github.com/n?page=3"));
        assert_eq!(next_link(Some("<https://x>; rel=\"last\"")), None);
        assert_eq!(next_link(Some("rel=\"next\"")), None);
        assert_eq!(next_link(None), None);
    }
}
