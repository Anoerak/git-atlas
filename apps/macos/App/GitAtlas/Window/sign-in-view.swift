import AppKit
import GitAtlasKit
import SwiftUI

// Shown in place of the pull requests and the inbox until a token is saved. The token goes to the Keychain and only to the host.
struct SignInView: View {
  @Environment(AppModel.self) private var app
  let message: String?
  @State private var host = ""
  @State private var token = ""

  private var github: GitHubModel { app.github }
  private var typedHost: String { GitHubEndpoints.normalizeHost(host).isEmpty ? GitHubEndpoints.dotCom : GitHubEndpoints.normalizeHost(host) }

  var body: some View {
    VStack(spacing: 18) {
      Image(systemName: "key.horizontal").font(.system(size: 30)).foregroundStyle(Theme.dim)
      Text("Sign in to GitHub").font(.system(size: 17, weight: .semibold)).foregroundStyle(Theme.strong)
      Text("Git Atlas reads your pull requests and notifications with a personal access token. It is kept in your Keychain and sent only to the host below.")
        .multilineTextAlignment(.center).foregroundStyle(Theme.secondary).frame(maxWidth: 380)
      VStack(alignment: .leading, spacing: 12) {
        field(String(localized: "Host")) { TextField("github.com", text: $host).textFieldStyle(.roundedBorder) }
        field(String(localized: "Token")) { SecureField("Paste a classic token with the repo scope", text: $token).textFieldStyle(.roundedBorder).onSubmit(submit) }
        HStack {
          Button { NSWorkspace.shared.open(GitHubEndpoints(host: typedHost).newTokenPage) } label: { Label("Create a token on \(typedHost)", systemImage: "arrow.up.right.square") }
            .buttonStyle(.glass)
          Spacer()
          Button("Sign in", action: submit).buttonStyle(.glassProminent).tint(Theme.accent).disabled(token.isEmpty || checking)
        }
        browser
        if checking {
          HStack(spacing: 8) { ProgressView().controlSize(.small); Text("Asking GitHub whose token this is…").foregroundStyle(Theme.dim) }
        } else if let message {
          Text(message).foregroundStyle(Theme.failing).fixedSize(horizontal: false, vertical: true)
        }
      }
      .padding(18).frame(width: 420).glassEffect(.regular, in: RoundedRectangle(cornerRadius: 20))
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
    .onAppear { if host.isEmpty { host = github.host } }
  }

  private var checking: Bool { github.session == .checking }

  // The browser sign-in, shown once an OAuth app's client ID is set in Settings: the code to type on GitHub, then the wait for the approval.
  @ViewBuilder private var browser: some View {
    if let device = github.device {
      VStack(alignment: .leading, spacing: 8) {
        Divider()
        Text("Enter this code on \(device.host)").foregroundStyle(Theme.muted)
        Text(device.code.userCode).font(.system(size: 26, weight: .semibold, design: .monospaced)).textSelection(.enabled)
        HStack(spacing: 8) { ProgressView().controlSize(.small); Text("Waiting for you to approve it…").foregroundStyle(Theme.dim) }
        HStack(spacing: 8) {
          Button("Copy code") { NSPasteboard.general.clearContents(); NSPasteboard.general.setString(device.code.userCode, forType: .string) }
          Button("Open GitHub") { NSWorkspace.shared.open(device.code.verificationURL) }
          Spacer()
          Button("Cancel") { github.cancelDeviceSignIn() }
        }
      }
    } else if !github.clientID.isEmpty {
      VStack(alignment: .leading, spacing: 8) {
        Divider()
        Button { github.startDeviceSignIn(hostText: host) } label: { Label("Sign in with \(typedHost) in the browser", systemImage: "person.badge.key") }
          .buttonStyle(.glass).disabled(checking)
      }
    }
  }

  private func field<Content: View>(_ label: String, @ViewBuilder _ content: () -> Content) -> some View {
    VStack(alignment: .leading, spacing: 4) {
      Text(label).foregroundStyle(Theme.muted)
      content()
    }
  }

  private func submit() {
    let host = host, token = token
    Task {
      await github.signIn(hostText: host, token: token)
      if github.isSignedIn { self.token = "" }
    }
  }
}

// Shows what is behind it once signed in, and the sign-in form until then.
struct GitHubGate<Content: View>: View {
  @Environment(AppModel.self) private var app
  @ViewBuilder var content: () -> Content

  var body: some View {
    switch app.github.session {
    case .signedIn: content()
    case .checking: SignInView(message: nil)
    case .signedOut(let message): SignInView(message: message)
    }
  }
}
