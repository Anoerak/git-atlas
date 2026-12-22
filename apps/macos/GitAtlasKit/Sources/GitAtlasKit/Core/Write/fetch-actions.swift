import Foundation

// Fetch every remote and drop the remote branches deleted there. It never waits for a password: a remote that needs one fails.
public func fetchAll(_ git: GitRunner) async throws {
  _ = try await git.run(["fetch", "--all", "--prune"], timeout: 0, env: ["GIT_TERMINAL_PROMPT": "0"])
}
