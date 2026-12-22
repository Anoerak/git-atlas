import AppKit
import SwiftUI

struct AccountsPane: View {
  @Environment(AppModel.self) private var app
  @AppStorage(StoreKey.githubClientID, store: AppDefaults.store) private var clientID = ""

  var body: some View {
    let github = app.github
    Form {
      Section("GitHub account") {
        if github.isSignedIn, let info = github.info {
          LabeledContent("Signed in as") { Text("\(info.name ?? info.login) (\(info.login))") }
          LabeledContent("Host") { Text(github.host) }
          if let expires = info.expires { LabeledContent("Token ends") { Text(expires.formatted(date: .abbreviated, time: .omitted)) } }
          if info.missingRepoScope { Text("The token has no repo scope, so private repositories are missing.").font(.caption).foregroundStyle(Theme.running) }
          if github.needsSSO {
            Text("The token needs SAML single sign-on authorisation on GitHub.").font(.caption).foregroundStyle(Theme.running)
            Button("Authorize token for SSO…") { NSWorkspace.shared.open(github.ssoURL) }
          }
          Button("Sign out", role: .destructive) { github.signOut() }
        } else {
          Text("Not signed in. Open Pull Requests or Inbox and enter a token.").foregroundStyle(.secondary)
        }
        Text("Tokens live in the Keychain. The app writes none to a file.").font(.caption).foregroundStyle(.secondary)
      }
      Section("Sign in with the browser") {
        TextField("OAuth app client ID", text: $clientID).textFieldStyle(.roundedBorder)
        Text("Optional. Register an OAuth app on your GitHub host (Settings, Developer settings, OAuth Apps), tick Enable Device Flow and paste its client ID here. The sign-in page then offers a browser sign-in that goes through your organisation's single sign-on. A token pasted by hand keeps working.")
          .font(.caption).foregroundStyle(.secondary)
      }
    }
    .formStyle(.grouped)
  }
}

struct RepositoriesPane: View {
  @Environment(AppModel.self) private var app

  var body: some View {
    Form {
      Section("Open repositories") {
        if app.repos.isEmpty { Text("No repository is open.").foregroundStyle(.secondary) }
        ForEach(app.repos, id: \.path) { repo in
          LabeledContent {
            Button("Remove") { app.remove(repo) }
          } label: {
            VStack(alignment: .leading, spacing: 2) {
              Text(repo.name)
              Text(repo.path.replacingOccurrences(of: NSHomeDirectory(), with: "~")).font(.caption).foregroundStyle(.secondary)
            }
          }
        }
        Button("Add Repository…") { app.chooseRepository() }
      }
    }
    .formStyle(.grouped)
  }
}
