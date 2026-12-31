import Testing
@testable import GitAtlasKit

@Suite struct NotificationLinkTests {
  private func link(_ type: String, _ reason: String, subject: String? = nil) -> String? {
    var about: [String: JSON] = ["type": .string(type), "title": .string("t")]
    if let subject { about["url"] = .string(subject) }
    return mapNotification(.object([
      "id": .string("1"), "reason": .string(reason), "subject": .object(about),
      "repository": .object(["full_name": .string("acme/tool"), "html_url": .string("https://github.com/acme/tool")]),
    ]))?.webUrl
  }

  @Test func aSecurityAlertOpensTheAlertsOfItsRepository() {
    #expect(link("RepositoryVulnerabilityAlert", "security_alert") == "https://github.com/acme/tool/security/dependabot")
  }

  @Test func aSubjectWithAPageOfItsOwnKeepsIt() {
    #expect(link("Issue", "security_alert", subject: "https://api.github.com/repos/acme/tool/issues/4") == "https://github.com/acme/tool/issues/4")
    #expect(link("Something", "subscribed") == "https://github.com/acme/tool")
  }
}
