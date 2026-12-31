import AppKit
import SwiftUI

struct AccountsPane: View {
  @Environment(AppModel.self) private var app
  @AppStorage(StoreKey.githubClientID, store: AppDefaults.store) private var clientID = ""
  @AppStorage(StoreKey.githubProjects, store: AppDefaults.store) private var projects = false

  var body: some View {
    let github = app.github
    Form {
      SettingsHeader(pane: .accounts)
      Section {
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
      } header: {
        Text("GitHub account")
      } footer: {
        Text("Tokens live in the Keychain. The app writes none to a file.")
      }
      Section {
        Picker("Pull requests", selection: Binding(get: { Int(AppDefaults.pullsInterval) }, set: { AppDefaults.store.set($0, forKey: StoreKey.pullsInterval) })) {
          ForEach([(60, String(localized: "1 minute")), (120, String(localized: "2 minutes")), (300, String(localized: "5 minutes")), (600, String(localized: "10 minutes")), (1800, String(localized: "30 minutes"))], id: \.0) { Text($0.1).tag($0.0) }
        }
        Picker("Notifications", selection: Binding(get: { Int(AppDefaults.inboxInterval) }, set: { AppDefaults.store.set($0, forKey: StoreKey.inboxInterval) })) {
          ForEach([(60, String(localized: "1 minute")), (120, String(localized: "2 minutes")), (300, String(localized: "5 minutes")), (600, String(localized: "10 minutes"))], id: \.0) { Text($0.1).tag($0.0) }
        }
        LabeledContent("Local repositories") { Text("automatic").foregroundStyle(.secondary) }
      } header: {
        Text("Refresh")
      } footer: {
        Text("GitHub has no push channel for this app, so it polls, and never faster than GitHub asks. Local repositories are read when their files change, not on a timer.")
      }
      Section {
        TextField("OAuth app client ID", text: $clientID)
      } header: {
        Text("Sign in with the browser")
      } footer: {
        Text("Optional. Register an OAuth app on your GitHub host (Settings, Developer settings, OAuth Apps), tick Enable Device Flow and paste its client ID here. The sign-in page then offers a browser sign-in that goes through your organisation's single sign-on. A token pasted by hand keeps working.")
      }
      Section {
        Toggle("Ask for access to Projects", isOn: $projects)
      } footer: {
        Text("Adds the project scope at the next browser sign-in, so a pull request's projects can be read and changed. A token made by hand needs that scope itself.")
      }
    }
    .formStyle(.grouped)
  }
}

struct RepositoriesPane: View {
  @Environment(AppModel.self) private var app

  var body: some View {
    Form {
      SettingsHeader(pane: .repositories)
      Section("Open repositories") {
        if app.hub.repos.isEmpty { Text("No repository is open.").foregroundStyle(.secondary) }
        ForEach(app.hub.repos, id: \.path) { repo in
          LabeledContent {
            Button("Remove") { app.hub.remove(repo) }
          } label: {
            VStack(alignment: .leading, spacing: 2) {
              Text(repo.name)
              Text(repo.path.replacingOccurrences(of: NSHomeDirectory(), with: "~")).font(.caption).foregroundStyle(.secondary)
            }
          }
        }
        HStack {
          Button("Add Repository…") { app.chooseRepository() }
          Button("Add a Folder of Repositories…") { app.chooseRepositoryFolder() }
            .help("Looks up to three levels down for folders with a .git and adds each one.")
        }
        if let note = app.scanNote { Text(note).font(.caption).foregroundStyle(.secondary) }
      }
    }
    .formStyle(.grouped)
  }
}
