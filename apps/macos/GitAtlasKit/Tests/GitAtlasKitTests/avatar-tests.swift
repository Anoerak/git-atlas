import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct AvatarTests {
  private func info(email: String? = nil, avatarUrl: String? = nil) -> TokenInfo {
    TokenInfo(login: "mira", name: nil, scopes: ["repo"], expires: nil, ssoRequired: false, avatarUrl: avatarUrl, email: email)
  }

  private func image(_ status: Int = 200, type: String = "image/png") -> HTTPResult {
    HTTPResult(status: status, headers: ["content-type": type], body: Data([1, 2, 3]))
  }

  @Test func gravatarHashesTheTrimmedLowerCaseEmailWithSHA256() {
    let url = gravatarURL(email: "  MyEmailAddress@Example.com ", size: 64)
    #expect(url?.absoluteString == "https://gravatar.com/avatar/84059b07d4be67b806386c0aad8070a23f18836bbaae342275dc0a83414c32ee?s=64&d=404")
    #expect(gravatarURL(email: "   ", size: 64) == nil)
  }

  @Test func theGravatarComesBeforeTheGitHubPictureAndTheSizeIsSet() {
    let urls = avatarCandidates(for: info(email: "mira@lumen-labs.example", avatarUrl: "https://avatars.githubusercontent.com/u/7?v=4"), size: 48)
    #expect(urls.count == 2)
    #expect(urls[0].host == "gravatar.com")
    #expect(urls[1].absoluteString == "https://avatars.githubusercontent.com/u/7?v=4&s=48")
  }

  @Test func withoutAnEmailOnlyTheGitHubPictureIsTried() {
    #expect(avatarCandidates(for: info(avatarUrl: "https://avatars.githubusercontent.com/u/7"), size: 48).count == 1)
    #expect(avatarCandidates(for: info(), size: 48).isEmpty)
  }

  @Test func addressesFromAResponseAreOnlyFollowedOverHttpsOrToTheLocalMachine() {
    #expect(avatarCandidates(for: info(avatarUrl: "http://example.com/a.png"), size: 48).isEmpty)
    #expect(avatarCandidates(for: info(avatarUrl: "file:///etc/passwd"), size: 48).isEmpty)
    #expect(avatarCandidates(for: info(avatarUrl: "http://127.0.0.1:8931/a.png"), size: 48).count == 1)
  }

  @Test func aMissingGravatarFallsThroughToTheNextPictureAndNoTokenIsSent() async {
    let transport = StubTransport { request, _ in request.url?.host == "gravatar.com" ? self.image(404, type: "text/plain") : self.image() }
    let data = await fetchAvatar([URL(string: "https://gravatar.com/avatar/x?d=404")!, URL(string: "https://avatars.example.com/u/7")!], transport: transport)
    #expect(data == Data([1, 2, 3]))
    #expect(transport.requests.count == 2)
    #expect(transport.requests.allSatisfy { $0.value(forHTTPHeaderField: "Authorization") == nil })
  }

  @Test func somethingThatIsNotAnImageIsSkipped() async {
    let transport = StubTransport { _, _ in self.image(200, type: "text/html") }
    #expect(await fetchAvatar([URL(string: "https://avatars.example.com/u/7")!], transport: transport) == nil)
  }
}
