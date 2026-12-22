import AppKit
import GitAtlasKit
import SwiftUI

// Who is signed in, when the token ends, and how to leave: in the toolbar of the pull requests and the inbox.
struct AccountMenu: View {
  @Environment(AppModel.self) private var app

  var body: some View {
    let github = app.github
    Menu {
      if let info = github.info {
        Text("\(info.name ?? info.login) (\(info.login))")
        Text(github.host)
        if let expires = info.expires { Text("Token ends \(expires.formatted(date: .abbreviated, time: .omitted))") }
        if info.missingRepoScope { Text("The token has no repo scope, so private repositories are missing") }
        if github.needsSSO { Button("Authorize Token for SSO…") { NSWorkspace.shared.open(github.ssoURL) } }
        Divider()
      }
      Button("Refresh") { Task { await github.refreshAll() } }.keyboardShortcut("r")
      Button("Sign out", role: .destructive) { github.signOut() }
    } label: {
      HStack(spacing: 5) {
        AccountAvatar(data: github.avatarData, name: github.info?.name ?? github.info?.login ?? "?", key: github.info?.login ?? "", size: 22)
        Image(systemName: "chevron.down").font(.system(size: 8, weight: .bold)).foregroundStyle(.secondary)
      }
      .padding(.horizontal, 2)
    }
    .menuIndicator(.hidden)
    .help("Account")
  }
}

// The profile picture in a circle, or the initials on the person's colour until there is one.
struct AccountAvatar: View {
  let data: Data?
  let name: String
  let key: String
  let size: CGFloat

  var body: some View {
    if let data, let image = NSImage(data: data) {
      Image(nsImage: image).resizable().scaledToFill().frame(width: size, height: size).clipShape(Circle())
    } else {
      AvatarView(name: name, key: key, size: size)
    }
  }
}
