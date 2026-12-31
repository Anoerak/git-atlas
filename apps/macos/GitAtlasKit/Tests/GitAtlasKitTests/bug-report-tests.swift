import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct BugReportTests {
  private let info: [String: Any] = [
    "CFBundleShortVersionString": "1.0.0", "CFBundleVersion": "11", "GitAtlasCommit": "3af339b12345", "DTXcode": "2730", "DTXcodeBuild": "27A1", "LSMinimumSystemVersion": "27.0",
  ]
  private let os = OperatingSystemVersion(majorVersion: 27, minorVersion: 3, patchVersion: 0)

  private func facts() -> SystemFacts { SystemFacts.read(info: info, configuration: "release", os: os, language: "de-DE") }

  @Test func theLinesNameTheBuildTheSystemAndTheLanguage() {
    let lines = facts().lines.split(separator: "\n").map(String.init)
    #expect(lines.count == 4)
    #expect(lines[0] == "- Git Atlas: 1.0.0 (build 11)")
    #expect(lines[1].hasPrefix("- Build: commit 3af339b12345, Xcode 27.3 (27A1), release, "))
    #expect(lines[1].hasSuffix("-apple-macos27.0"))
    #expect(lines[2].hasPrefix("- System: macOS 27.3, "))
    #expect(lines[3] == "- Language: de-DE")
  }

  @Test func whatIsNotKnownIsLeftOut() {
    #expect(SystemFacts().lines == "")
    var bare = SystemFacts()
    bare.version = "1.0.0"
    #expect(bare.lines == "- Git Atlas: 1.0.0")
    let noCheckout = SystemFacts.read(info: ["DTXcode": "2701"], configuration: "debug", os: os, language: "")
    #expect(noCheckout.compiler == "Xcode 27.0.1")
    #expect(!noCheckout.lines.contains("commit"))
    #expect(!noCheckout.lines.contains("Language"))
  }

  @Test func theAboutWindowHasALabelAndAValueForWhatIsKnown() {
    let rows = facts().rows
    #expect(rows.map(\.label) == ["Commit", "Built with", "Build", "System", "Language"])
    #expect(rows.map(\.value).prefix(3) == ["3af339b12345", "Xcode 27.3 (27A1)", "Release"])
    #expect(rows.last?.value == "German (Germany)")
    #expect(SystemFacts().rows.isEmpty)
  }

  @Test func aValueCannotBreakTheListOrRunLong() {
    var odd = SystemFacts()
    odd.version = "1.0.0"
    odd.language = "en\n- Token: abc"
    #expect(odd.lines == "- Git Atlas: 1.0.0\n- Language: en- Token: abc")
    odd.version = String(repeating: "x", count: 500)
    #expect(odd.lines.split(separator: "\n")[0].count == "- Git Atlas: ".count + 120)
  }

  @Test func nothingAboutThePersonOrTheComputerIsInTheText() {
    let text = BugReport.skeleton(SystemFacts.read(info: Bundle.main.infoDictionary ?? [:], configuration: "debug"))
    var host = [CChar](repeating: 0, count: 256)
    gethostname(&host, host.count - 1)
    let machine = String(decoding: host.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }, as: UTF8.self)
    for private_ in [NSHomeDirectory(), NSFullUserName(), "/" + NSUserName(), machine] where private_.count > 1 {
      #expect(!text.contains(private_), "\(private_) is in the report")
    }
  }

  @Test func aReportIsWrittenWhenThePersonAddedSomething() {
    let blank = BugReport.skeleton(facts())
    #expect(blank.hasPrefix("## What happens\n\n\n\n## System\n\n- Git Atlas: 1.0.0 (build 11)"))
    #expect(!BugReport.isWritten(blank, facts()))
    #expect(!BugReport.isWritten("", facts()))
    #expect(!BugReport.isWritten("  \(blank)  ", facts()))
    #expect(BugReport.isWritten(blank.replacingOccurrences(of: "What happens\n\n", with: "What happens\n\nIt stops.\n"), facts()))
  }

  @Test func theIssuePageHasTheTextEscapedAndIsRefusedWhenTooLong() {
    let page = BugReport.newIssuePage(title: " It stops ", body: "a b\n& c=d#e+f")
    #expect(page?.absoluteString == "https://github.com/Anoerak/git-atlas/issues/new?labels=bug&title=It%20stops&body=a%20b%0A%26%20c%3Dd%23e%2Bf")
    #expect(BugReport.newIssuePage(title: "t", body: String(repeating: "x", count: 7000)) == nil)
    #expect(BugReport.blankIssuePage.absoluteString == "https://github.com/Anoerak/git-atlas/issues/new?labels=bug")
  }

  @Test func theIssueIsMadeOnceWithTheBugLabel() async throws {
    let transport = StubTransport { _, _ in json(#"{"number":7,"html_url":"https://github.com/Anoerak/git-atlas/issues/7"}"#, status: 201) }
    let made = try await BugReport.create(makeClient(transport), title: " It stops ", body: "text")
    #expect(made.number == 7)
    #expect(transport.requests.count == 1)
    let request = try #require(transport.requests.first)
    #expect(request.httpMethod == "POST")
    #expect(request.url?.absoluteString == "https://api.github.com/repos/Anoerak/git-atlas/issues")
    let sent = try JSON(data: try #require(request.httpBody))
    #expect(sent["title"].string == "It stops")
    #expect(sent["labels"].array == [.string("bug")])
  }

  @Test func aRefusalOrAnAnswerWithoutAnIssueIsAnError() async {
    for answer in [json("{}", status: 403), json("{}", status: 201), json(#"{"number":7,"html_url":"file:///x"}"#, status: 201), json("{}", status: 500)] {
      let transport = StubTransport { _, _ in answer }
      await #expect(throws: GitHubError.self) { try await BugReport.create(makeClient(transport), title: "t", body: "b") }
      #expect(transport.requests.count == 1, "a write is not repeated")
    }
  }
}
