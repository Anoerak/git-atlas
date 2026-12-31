import Foundation
import GitAtlasKit

// Opening a pull request from a branch: what is read from the repository, what GitHub says the repository offers, then the form.
// The branch has to be on the remote already.
struct OpenPullDialog {
  var branch: String
  var facts: PullStartFacts
  var choices: RepoChoices
  var bases: [String]
  var base: String
  var title: String
  var body: String
  var draft = false
  var labels: Set<String> = []
  var milestone: Int?
  var assignees = ""
  var busy = false
  var writing = false
  var failure: String?
  // Set once GitHub has made it, with what could not be set afterwards.
  var made: CreatedPull?
  var note: String?
}

extension RepoModel {
  // `branch` is the one to open it from, or the one that is checked out.
  func openPull(from branch: String?, github: GitHubModel) async {
    guard !openingPull, openPullDialog == nil else { return }
    actionFailure = nil
    guard let branch = branch ?? headName else { return say(String(localized: "Check out a branch first: a pull request is opened from one.")) }
    guard github.isSignedIn else { return say(String(localized: "Sign in to GitHub first, in Settings under Accounts.")) }
    openingPull = true
    defer { openingPull = false }
    do {
      let facts = try await readPullStartFacts(git, root: path, branch: branch, host: github.host)
      guard facts.pushed else { return say(String(localized: "\(branch) is not on \(facts.remote) yet. Push it first, then open the pull request.")) }
      guard let choices = try await fetchRepoChoices(github.client(), repo: facts.repo) else { return say(String(localized: "GitHub did not answer for \(facts.repo).")) }
      let bases = baseChoices(defaultBranch: choices.defaultBranch, remoteBranches: facts.remoteBranches, head: facts.head)
      guard let base = bases.first else { return say(String(localized: "\(facts.remote) has no other branch to open a pull request into.")) }
      let ahead = await commitsAhead(git, remote: facts.remote, base: base, branch: branch)
      openPullDialog = OpenPullDialog(
        branch: branch, facts: facts, choices: choices, bases: bases, base: base,
        title: defaultPullTitle(branch: branch, subject: facts.subject, commits: ahead),
        body: defaultPullBody(template: facts.template, commitBody: facts.body, commits: ahead))
    } catch let refused as PullStartRefused {
      say(refused.message)
    } catch {
      let text = github.handle(error)
      if !text.isEmpty { say(text) }
    }
  }

  func closeOpenPull() {
    pullTextTask?.cancel()
    pullTextTask = nil
    openPullDialog = nil
  }

  // The form's Write button: the branch's commits and changes go to the assistant after the person agreed, and the reply fills the form.
  func writePullText() {
    guard let dialog = openPullDialog, !dialog.writing, !dialog.busy else { return }
    let config = AppDefaults.assist
    do { try assistantProgram(config) } catch {
      openPullDialog?.failure = (error as? AssistError)?.message ?? RepoModel.describe(error)
      return
    }
    openPullDialog?.writing = true
    openPullDialog?.failure = nil
    pullTextTask = Task { await fillPullText(dialog, config: config) }
  }

  private func fillPullText(_ dialog: OpenPullDialog, config: AssistConfig) async {
    let request = PullTextRequest(
      remote: dialog.facts.remote, base: dialog.base, branch: dialog.branch, template: dialog.facts.template,
      labels: dialog.choices.canTriage ? dialog.choices.labels : [], milestones: dialog.choices.canTriage ? dialog.choices.milestones.map(\.title) : [])
    // A closed form is a cancelled task, and whatever it was doing must not land in the next one.
    defer { if !Task.isCancelled { openPullDialog?.writing = false } }
    do {
      let job = try await preparePullText(git, request: request, config: config)
      try Task.checkCancellation()
      if AppDefaults.copilotConfirm {
        guard let answer = Prompts.ask(String(localized: "Send the changes of this branch to \(config.provider.noun)?"), detail: job.consent, buttons: [String(localized: "Send"), String(localized: "Send, and do not ask again")]) else { return }
        if answer == 1 { AppDefaults.store.set(false, forKey: StoreKey.copilotConfirm) }
      }
      let reply = try await runAssistant(prompt: job.prompt, config: config)
      let text = try parsePullText(reply, labels: request.labels.map(\.name), milestones: request.milestones, from: config.provider)
      try Task.checkCancellation()
      openPullDialog?.title = text.title
      openPullDialog?.body = text.body
      openPullDialog?.labels = Set(text.labels)
      openPullDialog?.milestone = dialog.choices.milestones.first { $0.title == text.milestone }?.number
    } catch is CancellationError {
    } catch let refused as PullStartRefused {
      openPullDialog?.failure = refused.message
    } catch let error as AssistError {
      openPullDialog?.failure = error.message
    } catch {
      openPullDialog?.failure = RepoModel.describe(error)
    }
  }

  // The pull request first, then the labels, the people and the milestone, each its own request, so that one that is refused
  // leaves the pull request made and is said afterwards. None is repeated: a second try could make a second pull request.
  func createPullRequest(github: GitHubModel) async {
    guard let dialog = openPullDialog, !dialog.busy, !dialog.writing, dialog.made == nil else { return }
    openPullDialog?.busy = true
    openPullDialog?.failure = nil
    let client = github.client()
    let repo = dialog.facts.repo
    let made: CreatedPull
    do {
      made = try await createPull(client, repo: repo, new: NewPull(title: dialog.title, body: dialog.body, head: dialog.facts.head, base: dialog.base, draft: dialog.draft))
    } catch {
      openPullDialog?.busy = false
      openPullDialog?.failure = github.handle(error)
      return
    }
    var refused: [(what: String, message: String)] = []
    func attempt(_ what: String, _ change: () async throws -> Void) async {
      do { try await change() } catch { refused.append((what, github.handle(error))) }
    }
    if dialog.choices.canTriage {
      let labels = dialog.choices.labels.map(\.name).filter(dialog.labels.contains)
      let assignees = typedNames(dialog.assignees)
      if !labels.isEmpty { await attempt(String(localized: "what.labels", defaultValue: "labels")) { try await addLabels(client, repo: repo, number: made.number, labels: labels) } }
      if !assignees.isEmpty { await attempt(String(localized: "what.assignees", defaultValue: "assignees")) { try await addAssignees(client, repo: repo, number: made.number, logins: assignees) } }
      if let milestone = dialog.milestone { await attempt(String(localized: "what.milestone", defaultValue: "milestone")) { try await setMilestone(client, repo: repo, number: made.number, milestone: milestone) } }
    }
    openPullDialog?.busy = false
    openPullDialog?.made = made
    openPullDialog?.note = partialNote(refused)
    await github.refreshPulls()
  }
}
