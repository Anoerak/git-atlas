import Foundation
import Testing
@testable import GitAtlasKit

private let code = DeviceCode(deviceCode: "dev123", userCode: "WDJB-MJHT", verificationURL: URL(string: "https://acme.ghe.com/login/device")!, interval: 5, expiresIn: 900)

private func flow(_ transport: StubTransport) -> DeviceFlow {
  DeviceFlow(endpoints: GitHubEndpoints(host: "acme.ghe.com"), clientID: "Iv1.abc", transport: transport)
}

struct DeviceFlowTests {
  @Test func startAsksTheHostForACodeWithTheScopes() async throws {
    let transport = StubTransport { _, _ in
      json(#"{"device_code":"dev123","user_code":"WDJB-MJHT","verification_uri":"https://acme.ghe.com/login/device","expires_in":900,"interval":5}"#)
    }
    #expect(try await flow(transport).start() == code)
    let request = try #require(transport.requests.first)
    #expect(request.url?.absoluteString == "https://acme.ghe.com/login/device/code")
    #expect(request.httpMethod == "POST")
    #expect(String(data: request.httpBody ?? Data(), encoding: .utf8) == "client_id=Iv1.abc&scope=repo%20read:org")
  }

  @Test func pollingWaitsThenSlowsDownThenReturnsTheToken() async throws {
    let transport = StubTransport { _, call in
      switch call {
      case 1: json(#"{"error":"authorization_pending"}"#)
      case 2: json(#"{"error":"slow_down","interval":10}"#)
      default: json(#"{"access_token":"gho_abc","token_type":"bearer","scope":"repo"}"#)
      }
    }
    let waits = Waits()
    let token = try await flow(transport).token(for: code) { waits.add($0) }
    #expect(token == "gho_abc")
    #expect(waits.all == [5, 5, 10])
    let request = try #require(transport.requests.last)
    #expect(request.url?.absoluteString == "https://acme.ghe.com/login/oauth/access_token")
    #expect(String(data: request.httpBody ?? Data(), encoding: .utf8) == "client_id=Iv1.abc&device_code=dev123&grant_type=urn:ietf:params:oauth:grant-type:device_code")
  }

  @Test(arguments: [("access_denied", DeviceFlowError.denied), ("expired_token", .expired), ("device_flow_disabled", .notEnabled)])
  func aRefusalEndsThePolling(error: String, expected: DeviceFlowError) async throws {
    let transport = StubTransport { _, _ in json(#"{"error":"\#(error)"}"#) }
    await #expect(throws: expected) { try await flow(transport).token(for: code) { _ in } }
  }

  @Test func aCodeThatNeverGetsApprovedExpires() async throws {
    let transport = StubTransport { _, _ in json(#"{"error":"authorization_pending"}"#) }
    let short = DeviceCode(deviceCode: "d", userCode: "U", verificationURL: code.verificationURL, interval: 5, expiresIn: 12)
    await #expect(throws: DeviceFlowError.expired) { try await flow(transport).token(for: short) { _ in } }
    #expect(transport.requests.count == 3)
  }

  @Test func startSaysWhenTheOAuthAppHasNoDeviceFlow() async throws {
    let transport = StubTransport { _, _ in json(#"{"error":"device_flow_disabled","error_description":"Device flow must be explicitly enabled"}"#) }
    await #expect(throws: DeviceFlowError.notEnabled) { try await flow(transport).start() }
  }

  @Test func theSsoLinkIsReadFromTheHeaderAndOnlyIfItIsHttps() {
    #expect(ssoAuthorizeURL(header: "required; url=https://acme.ghe.com/orgs/acme/sso?authorization_request=ABC")?.absoluteString == "https://acme.ghe.com/orgs/acme/sso?authorization_request=ABC")
    #expect(ssoAuthorizeURL(header: "partial-results; organizations=1,2") == nil)
    #expect(ssoAuthorizeURL(header: "required; url=http://evil.example/x") == nil)
    #expect(ssoAuthorizeURL(header: "required; url=javascript:alert(1)") == nil)
    #expect(ssoAuthorizeURL(header: nil) == nil)
  }

  @Test func theLoginHostIsTheHostItselfAndTheTokenPageSitsThere() {
    let endpoints = GitHubEndpoints(host: "acme.ghe.com")
    #expect(endpoints.login.absoluteString == "https://acme.ghe.com")
    #expect(endpoints.tokensPage.absoluteString == "https://acme.ghe.com/settings/tokens")
    #expect(GitHubEndpoints(host: "github.com").login.absoluteString == "https://github.com")
  }
}
