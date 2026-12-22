import Foundation
import GitAtlasKit

extension GitHubModel {
  // The Gravatar of the profile's public email if there is one, else the picture GitHub shows. The token is not sent to either.
  func loadAvatar() async {
    guard let info else { return }
    avatarData = await fetchAvatar(avatarCandidates(for: info, size: 64))
  }
}
