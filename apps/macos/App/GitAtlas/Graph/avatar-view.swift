import AppKit
import GitAtlasKit
import SwiftUI

// A person's picture when one of `sources` loads, else their initials on a colour that stays the same for the same person.
struct AvatarView: View {
  let name: String
  let key: String
  var size: CGFloat = 18
  // Addresses to try in order; the initials show until one loads and stay when none does.
  var sources: [URL] = []
  @State private var picture: NSImage?

  private static let colors: [Color] = [0x4f7fe0, 0xc9822b, 0x1f9d8a, 0xa45bd0, 0xd0577a, 0x5a9e3a, 0x3a8fb7, 0xb5651d].map { Color(hex: $0) }

  private var color: Color {
    let seed = key.isEmpty ? name : key
    return Self.colors[seed.utf8.reduce(0) { ($0 &* 31 &+ Int($1)) & 0x7fff_ffff } % Self.colors.count]
  }

  var body: some View {
    ZStack {
      Text(Format.initials(name))
        .font(.system(size: size * 0.47, weight: .bold)).foregroundStyle(.white)
        .frame(width: size, height: size)
        .background(color, in: Circle())
      if let picture { Image(nsImage: picture).resizable().scaledToFill().frame(width: size, height: size).clipShape(Circle()) }
    }
    .frame(width: size, height: size)
    .task(id: sources) {
      picture = nil
      for url in sources {
        if let image = await AvatarStore.shared.image(url) {
          picture = image
          return
        }
      }
    }
  }
}

// A commit author's picture when the setting is on, else the initials.
struct CommitAvatar: View {
  let name: String
  let key: String
  var size: CGFloat = 18
  @AppStorage(StoreKey.gravatar, store: AppDefaults.store) private var pictures = true

  var body: some View {
    AvatarView(name: name, key: key, size: size, sources: pictures ? source.map { [$0] } ?? [] : [])
  }

  private var source: URL? {
    authorPictureURL(key: key, size: Int(size * 3), gravatar: AppDefaults.gravatarBase, github: AppDefaults.githubPictureBase)
  }
}

// A pull request author's GitHub picture, or the initials.
struct PullAvatar: View {
  let pr: PullRequest
  var size: CGFloat = 18

  var body: some View {
    AvatarView(name: pr.author, key: pr.author, size: size, sources: avatarURL(pr.authorAvatar, size: Int(size * 3)).map { [$0] } ?? [])
  }
}
