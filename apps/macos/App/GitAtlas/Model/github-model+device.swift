import AppKit
import GitAtlasKit

// A browser sign-in that is waiting for the person to approve the code on GitHub.
struct DeviceSignIn: Equatable {
  var code: DeviceCode
  var host: String
}

// Sign-in in the browser with an OAuth app's client ID (device flow), and the way out of single sign-on for a token that is refused.
extension GitHubModel {
  var clientID: String { (AppDefaults.store.string(forKey: StoreKey.githubClientID) ?? "").trimmingCharacters(in: .whitespacesAndNewlines) }

  var needsSSO: Bool { samlBlocked || info?.ssoRequired == true }

  // The link GitHub gave for this token, else the list of the person's tokens where each can be authorised for an organisation.
  var ssoURL: URL { info?.ssoURL ?? GitHubEndpoints(host: host, base: apiBase).tokensPage }

  func startDeviceSignIn(hostText: String) {
    let host = GitHubEndpoints.normalizeHost(hostText).isEmpty ? GitHubEndpoints.dotCom : GitHubEndpoints.normalizeHost(hostText)
    guard !clientID.isEmpty else {
      session = .signedOut(String(localized: "Enter an OAuth app client ID in Settings, Accounts, to sign in with the browser."))
      return
    }
    deviceTask?.cancel()
    let flow = DeviceFlow(endpoints: GitHubEndpoints(host: host, base: apiBase), clientID: clientID)
    deviceTask = Task {
      do {
        // Projects are asked for only when wanted: the scope lets the token change every project the person can.
        let code = try await flow.start(scope: AppDefaults.store.bool(forKey: StoreKey.githubProjects) ? "repo read:org project" : "repo read:org")
        device = DeviceSignIn(code: code, host: host)
        // The stand-in server in a debug build has no browser page to show.
        if apiBase == nil { NSWorkspace.shared.open(code.verificationURL) }
        let token = try await flow.token(for: code)
        device = nil
        await signIn(hostText: host, token: token)
      } catch is CancellationError {
        device = nil
      } catch let error as DeviceFlowError {
        device = nil
        session = .signedOut(error.message)
      } catch {
        device = nil
        session = .signedOut(describe(error))
      }
    }
  }

  func cancelDeviceSignIn() {
    deviceTask?.cancel()
    deviceTask = nil
    device = nil
  }
}
