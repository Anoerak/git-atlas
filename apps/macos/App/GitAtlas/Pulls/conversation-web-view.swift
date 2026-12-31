import AppKit
import GitAtlasKit
import SwiftUI
import WebKit

// The conversation as GitHub shows it. The page carries no script and its policy allows none; a clicked link goes to the
// browser, and the app's own links come back to the app.
struct ConversationWebView: NSViewRepresentable {
  let html: String
  // Which pull request this is: a new version of the same one keeps the place that was scrolled to.
  let page: String
  let actionKey: String
  let onAction: (PageRequest) -> Void

  func makeCoordinator() -> Coordinator { Coordinator() }

  func makeNSView(context: Context) -> WKWebView {
    let configuration = WKWebViewConfiguration()
    configuration.defaultWebpagePreferences.allowsContentJavaScript = false
    let view = WKWebView(frame: .zero, configuration: configuration)
    view.navigationDelegate = context.coordinator
    return view
  }

  func updateNSView(_ view: WKWebView, context: Context) {
    context.coordinator.actionKey = actionKey
    context.coordinator.onAction = onAction
    guard context.coordinator.html != html else { return }
    context.coordinator.html = html
    context.coordinator.load(page, in: view)
  }

  final class Coordinator: NSObject, WKNavigationDelegate {
    var html = ""
    var actionKey = ""
    var onAction: ((PageRequest) -> Void)?
    private var page = ""
    private var scrolled: Double?

    func load(_ next: String, in view: WKWebView) {
      let same = next == page
      page = next
      // While the last version is still loading, the place noted for it is the one to keep.
      guard same, !view.isLoading else {
        if !same { scrolled = nil }
        view.loadHTMLString(html, baseURL: nil)
        return
      }
      // The app's own script runs; the page's is switched off.
      view.evaluateJavaScript("window.scrollY") { [weak self, weak view] value, _ in
        guard let self, let view else { return }
        scrolled = (value as? NSNumber)?.doubleValue
        view.loadHTMLString(html, baseURL: nil)
      }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
      if let scrolled { webView.evaluateJavaScript("window.scrollTo(0, \(scrolled))", completionHandler: nil) }
      scrolled = nil
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping @MainActor (WKNavigationActionPolicy) -> Void) {
      guard action.navigationType == .linkActivated, let url = action.request.url else { return decisionHandler(.allow) }
      if url.scheme == "https" || url.scheme == "http" { NSWorkspace.shared.open(url) }
      if let request = pageAction(from: url, key: actionKey) { onAction?(request) }
      decisionHandler(.cancel)
    }
  }
}
