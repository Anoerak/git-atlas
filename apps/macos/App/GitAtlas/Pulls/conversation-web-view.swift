import AppKit
import SwiftUI
import WebKit

// The conversation as GitHub shows it. The page carries no script and its policy allows none; a clicked link goes to the browser.
struct ConversationWebView: NSViewRepresentable {
  let html: String

  func makeCoordinator() -> Coordinator { Coordinator() }

  func makeNSView(context: Context) -> WKWebView {
    let configuration = WKWebViewConfiguration()
    configuration.defaultWebpagePreferences.allowsContentJavaScript = false
    let view = WKWebView(frame: .zero, configuration: configuration)
    view.navigationDelegate = context.coordinator
    return view
  }

  func updateNSView(_ view: WKWebView, context: Context) {
    guard context.coordinator.html != html else { return }
    context.coordinator.html = html
    view.loadHTMLString(html, baseURL: nil)
  }

  final class Coordinator: NSObject, WKNavigationDelegate {
    var html = ""

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping @MainActor (WKNavigationActionPolicy) -> Void) {
      guard action.navigationType == .linkActivated, let url = action.request.url else { return decisionHandler(.allow) }
      if url.scheme == "https" || url.scheme == "http" { NSWorkspace.shared.open(url) }
      decisionHandler(.cancel)
    }
  }
}
