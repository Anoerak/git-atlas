import Foundation

// The X-GitHub-SSO header is "required; url=https://<host>/orgs/<org>/sso?authorization_request=..." when a token must be authorised for an
// organisation, and "partial-results; organizations=1,2" when some results were left out. Only an https link is followed.
public func ssoAuthorizeURL(header: String?) -> URL? {
  guard let header, header.hasPrefix("required"), let range = header.range(of: "url=") else { return nil }
  let rest = header[range.upperBound...]
  let text = rest.prefix { $0 != ";" }.trimmingCharacters(in: .whitespaces)
  guard let url = URL(string: text), url.scheme == "https", url.host != nil else { return nil }
  return url
}
