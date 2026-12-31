import Foundation

// The code to type on GitHub and where to type it.
public struct DeviceCode: Sendable, Equatable {
  public var deviceCode: String
  public var userCode: String
  public var verificationURL: URL
  public var interval: Int
  public var expiresIn: Int
}

public enum DeviceFlowError: Error, Sendable, Equatable {
  case notEnabled
  case expired
  case denied
  case failed(String)

  public var message: String {
    switch self {
    case .notEnabled: String(localized: "Device flow is not enabled for this OAuth app. Tick Enable Device Flow in the app's settings on GitHub.", bundle: .module)
    case .expired: String(localized: "The code expired before it was approved. Start again.", bundle: .module)
    case .denied: String(localized: "The sign-in was cancelled on GitHub.", bundle: .module)
    case .failed(let text): text
    }
  }
}

// Sign-in in the browser with an OAuth app's client ID and no secret: GitHub shows a code, the person approves it on the host (with their
// organisation's single sign-on), and the token comes back to the app. The token is an ordinary OAuth token, so notifications keep working.
public struct DeviceFlow: Sendable {
  let endpoints: GitHubEndpoints
  let clientID: String
  let transport: GitHubTransport

  public init(endpoints: GitHubEndpoints, clientID: String, transport: GitHubTransport = URLSessionTransport()) {
    self.endpoints = endpoints
    self.clientID = clientID
    self.transport = transport
  }

  public func start(scope: String = "repo read:org") async throws -> DeviceCode {
    let body = try await post("login/device/code", ["client_id": clientID, "scope": scope])
    try check(body)
    guard let device = body["device_code"].string, let user = body["user_code"].string, let link = body["verification_uri"].string.flatMap(URL.init(string:)) else {
      throw DeviceFlowError.failed(String(localized: "GitHub did not return a sign-in code", bundle: .module))
    }
    return DeviceCode(deviceCode: device, userCode: user, verificationURL: link, interval: body["interval"].int ?? 5, expiresIn: body["expires_in"].int ?? 900)
  }

  // Asks every `interval` seconds until the code is approved, refused or expired. `wait` is replaceable so a test does not sleep.
  public func token(for code: DeviceCode, wait: @Sendable (TimeInterval) async throws -> Void = { try await Task.sleep(for: .seconds($0)) }) async throws -> String {
    var interval = max(code.interval, 1)
    var waited = 0
    while waited <= code.expiresIn {
      try await wait(TimeInterval(interval))
      waited += interval
      let body = try await post(
        "login/oauth/access_token",
        ["client_id": clientID, "device_code": code.deviceCode, "grant_type": "urn:ietf:params:oauth:grant-type:device_code"])
      if let token = body["access_token"].string, !token.isEmpty { return token }
      if body["error"].string == "slow_down" {
        interval = body["interval"].int ?? interval + 5
        continue
      }
      if body["error"].string == "authorization_pending" { continue }
      try check(body)
      throw DeviceFlowError.failed(String(localized: "GitHub returned no token", bundle: .module))
    }
    throw DeviceFlowError.expired
  }

  private func check(_ body: JSON) throws {
    guard let error = body["error"].string else { return }
    switch error {
    case "device_flow_disabled": throw DeviceFlowError.notEnabled
    case "expired_token": throw DeviceFlowError.expired
    case "access_denied": throw DeviceFlowError.denied
    default: throw DeviceFlowError.failed(body["error_description"].string ?? error)
    }
  }

  private func post(_ path: String, _ fields: [String: String]) async throws -> JSON {
    var components = URLComponents()
    components.queryItems = fields.sorted { $0.key < $1.key }.map { URLQueryItem(name: $0.key, value: $0.value) }
    var request = URLRequest(url: endpoints.login.appendingPathComponent(path))
    request.httpMethod = "POST"
    request.setValue("application/json", forHTTPHeaderField: "Accept")
    request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
    request.setValue("Git Atlas", forHTTPHeaderField: "User-Agent")
    request.httpBody = Data((components.percentEncodedQuery ?? "").utf8)
    let result: HTTPResult
    do {
      result = try await transport.send(request)
    } catch let error as DeviceFlowError {
      throw error
    } catch is CancellationError {
      throw CancellationError()
    } catch {
      throw DeviceFlowError.failed(String(localized: "Network error: \(error.localizedDescription)", bundle: .module))
    }
    guard let body = try? JSON(data: result.body), body.isObject else { throw DeviceFlowError.failed(String(localized: "GitHub returned \(result.status)", bundle: .module)) }
    return body
  }
}
