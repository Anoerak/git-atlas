import AppKit

// The language of the app. macOS reads AppleLanguages from the app's own settings when it starts, which is also what
// System Settings writes for one app, so the two show the same choice.
enum AppLanguage {
  static let system = ""

  // English and the languages of the string catalogs, by their own names, as the Linux app lists them.
  static let choices: [(code: String, name: String)] = [
    ("en", "English"), ("da", "Dansk"), ("de", "Deutsch"), ("es", "Español"), ("fi", "Suomi"), ("fr", "Français"),
    ("is", "Íslenska"), ("it", "Italiano"), ("ja", "日本語"), ("ko", "한국어"), ("nb", "Norsk bokmål"), ("nl", "Nederlands"),
    ("pt-BR", "Português (Brasil)"), ("ru", "Русский"), ("sv", "Svenska"), ("zh-Hans", "简体中文"),
  ]

  // What the running app started with, to tell when a restart is due.
  static let atLaunch = chosen

  static var chosen: String {
    get {
      let own = Bundle.main.bundleIdentifier.flatMap { UserDefaults.standard.persistentDomain(forName: $0) }
      guard let first = (own?["AppleLanguages"] as? [String])?.first else { return system }
      return choices.first { first == $0.code || first.hasPrefix($0.code + "-") }?.code ?? system
    }
    set {
      if newValue == system {
        UserDefaults.standard.removeObject(forKey: "AppleLanguages")
      } else {
        UserDefaults.standard.set([newValue], forKey: "AppleLanguages")
      }
    }
  }

  static func restart() {
    let configuration = NSWorkspace.OpenConfiguration()
    configuration.createsNewApplicationInstance = true
    NSWorkspace.shared.openApplication(at: Bundle.main.bundleURL, configuration: configuration) { _, error in
      guard error == nil else { return }
      Task { @MainActor in NSApp.terminate(nil) }
    }
  }
}
