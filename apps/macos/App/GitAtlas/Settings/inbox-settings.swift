import GitAtlasKit
import SwiftUI

// What the inbox asks GitHub for, what it leaves out and what the count of what needs the person counts.
struct InboxPane: View {
  @Environment(AppModel.self) private var app
  @State private var place = ""
  @State private var problem: String?

  var body: some View {
    @Bindable var github = app.github
    Form {
      SettingsHeader(pane: .inbox)
      Section {
        Picker("Gather", selection: $github.inboxScope.mode) {
          Text("Everything not done").tag(InboxMode.all)
          Text("Only unread").tag(InboxMode.unread)
          Text("Only where you take part").tag(InboxMode.participating)
        }
        .pickerStyle(.radioGroup)
      } header: {
        Text("What to gather")
      } footer: {
        Text("\"Everything not done\" is the inbox as GitHub shows it. A change asks again at once.")
      }
      Section {
        ForEach(notificationReasons, id: \.self) { reason in
          Toggle(reasonText(reason).prefix(1).uppercased() + reasonText(reason).dropFirst(), isOn: shows(reason))
        }
      } header: {
        Text("Show threads about")
      } footer: {
        Text("Turn one off to leave its threads out of the list and the count. They stay one click away under Show hidden in the inbox.")
      }
      Section {
        ForEach(github.inboxScope.hiddenPlaces, id: \.self) { name in
          LabeledContent(name) { Button("Show again") { github.inboxScope.hiddenPlaces.removeAll { $0 == name } } }
        }
        HStack {
          TextField("Repository or organization", text: $place, prompt: Text("owner or owner/name")).onSubmit(leaveOut)
          Button("Leave out", action: leaveOut).disabled(place.trimmingCharacters(in: .whitespaces).isEmpty)
        }
        if let problem { Text(problem).foregroundStyle(Theme.failing) }
      } header: {
        Text("Leave out repositories and organizations")
      } footer: {
        Text("owner/name for one repository, owner for all of an organization's.")
      }
      Section {
        Toggle("Count only what needs you", isOn: $github.inboxScope.countOwn)
      } header: {
        Text("What the count counts")
      } footer: {
        Text("The number in the menu bar and the notch, and the widgets, then take from the inbox only the unread threads where you were asked to review, mentioned or assigned. Pull requests that need you count as before.")
      }
    }
    .formStyle(.grouped)
  }

  private func shows(_ reason: String) -> Binding<Bool> {
    Binding(
      get: { !app.github.inboxScope.hiddenReasons.contains(reason) },
      set: { on in
        if on { app.github.inboxScope.hiddenReasons.remove(reason) } else { app.github.inboxScope.hiddenReasons.insert(reason) }
      })
  }

  private func leaveOut() {
    guard !place.trimmingCharacters(in: .whitespaces).isEmpty else { return }
    guard let name = inboxPlace(place) else {
      problem = String(localized: "\"\(place)\" is not an owner or owner/name.")
      return
    }
    if !app.github.inboxScope.hiddenPlaces.contains(name) { app.github.inboxScope.hiddenPlaces.append(name) }
    place = ""
    problem = nil
  }
}
