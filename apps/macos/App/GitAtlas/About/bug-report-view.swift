import AppKit
import GitAtlasKit
import SwiftUI

// What is in the text box is exactly what is sent: opened on GitHub in the browser, or made into an issue with the signed in account.
struct BugReportView: View {
  @Environment(AppModel.self) private var app
  @State private var facts = AppFacts.current
  @State private var title = ""
  @State private var text = BugReport.skeleton(AppFacts.current)
  @State private var sending = false
  @State private var problem: String?
  @State private var made: CreatedIssue?

  // The issues are on github.com, whatever host the account is on.
  private var canCreate: Bool { app.github.isSignedIn && app.github.host == GitHubEndpoints.dotCom }

  var body: some View {
    VStack(alignment: .leading, spacing: 8) {
      Text("Title").font(.headline)
      TextField("Title", text: $title).labelsHidden()
      Text("The report, as it will be sent. Read it and take out anything private.").font(.headline).padding(.top, 4)
      TextEditor(text: $text).font(.system(size: 12, design: .monospaced)).scrollContentBackground(.hidden)
        .padding(6).background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
        .frame(minHeight: 240)
      if let problem { Text(problem).foregroundStyle(Theme.failing) }
      if let made {
        HStack {
          Text("Issue #\(String(made.number)) created. Thank you for the report.")
          Link("Open", destination: made.url)
        }
      }
      HStack(alignment: .top) {
        Text(canCreate ? "Create Issue makes it with your account on github.com, in the Git Atlas repository." : "To create the issue here, sign in with a github.com account. Otherwise open it on GitHub.")
          .font(.caption).foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading)
        Button("Open on GitHub") { openPage() }.disabled(sending || made != nil)
        Button("Create Issue") { create() }.keyboardShortcut(.defaultAction).disabled(!canCreate || sending || made != nil)
        if sending { ProgressView().controlSize(.small) }
      }
    }
    .padding(16)
    .frame(minWidth: 560, idealWidth: 620, minHeight: 440)
    // The window is kept after it closes: a report that was sent makes room for the next one.
    .onDisappear {
      guard made != nil else { return }
      title = ""
      text = BugReport.skeleton(facts)
      made = nil
    }
  }

  private func isReady() -> Bool {
    if title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
      problem = String(localized: "The title is empty.")
    } else if !BugReport.isWritten(text, facts) {
      problem = String(localized: "Write what happens first: the report holds only the system so far.")
    } else {
      problem = nil
    }
    return problem == nil
  }

  private func openPage() {
    guard isReady() else { return }
    if let page = BugReport.newIssuePage(title: title, body: text) {
      NSWorkspace.shared.open(page)
    } else {
      copyText(text)
      NSWorkspace.shared.open(BugReport.blankIssuePage)
      problem = String(localized: "The report is too long for an address, so it is copied: paste it into the page.")
    }
  }

  private func create() {
    guard isReady() else { return }
    sending = true
    Task {
      defer { sending = false }
      do {
        made = try await BugReport.create(app.github.client(), title: title, body: text)
      } catch {
        problem = app.github.handle(error)
      }
    }
  }
}
