import Testing
@testable import GitAtlasKit

private let esc = "\u{1b}"
private func colour(_ code: String, _ text: String) -> String { "\(esc)[\(code)m\(text)\(esc)[0m" }

private let diverged = """
From /tmp/remote
   1697c60..6739c8d  main       -> origin/main
hint: You have divergent branches and need to specify how to reconcile them.
hint: You can do so by running one of the following commands sometime before
hint: your next pull:
hint:
hint:   git config pull.rebase false  # merge
fatal: Need to specify how to reconcile divergent branches.

"""

// A pre-commit hook that frames its report in a box and colours it: git adds nothing of its own.
private let hookReport = [
  colour("0;36", "╔════════════════════════════════╗"),
  colour("0;36", "║       PRE-COMMIT CHECKS        ║"),
  colour("0;36", "╚════════════════════════════════╝"),
  "Checking 3 staged files...",
  "\(colour("1;31", "src/a.ts")): 2 problems",
  "  line 4: unused variable 'x'",
  "Commit blocked: fix the problems above",
].joined(separator: "\n")

struct GitMessageTests {
  @Test func picksTheFatalLineNotTheFetchOutputOrTheHintsBeforeIt() {
    #expect(gitMessage(diverged) == "fatal: Need to specify how to reconcile divergent branches.")
  }

  @Test func withNoFatalOrErrorLineItTakesTheFirstLineThatIsNotNoise() {
    #expect(gitMessage("There is no tracking information for the current branch.\nPlease specify which branch you want to merge with.\n") == "There is no tracking information for the current branch.")
    #expect(gitMessage("hint: something\nFrom /tmp/x\nthe actual problem\n") == "the actual problem")
  }

  @Test func keepsTheFilesThatFollowALineEndingInAColon() {
    let text = "error: Your local changes to the following files would be overwritten by merge:\n\ta.ts\n\tb.ts\nPlease commit your changes or stash them before you merge.\nAborting\n"
    #expect(gitMessage(text) == "error: Your local changes to the following files would be overwritten by merge: a.ts b.ts")
  }

  @Test func nothingInNothingOut() {
    #expect(gitMessage("") == "")
    #expect(gitMessage("\n\n") == "")
  }

  @Test func cleanOutputRemovesColoursAndKeepsOnlyTheLastRedrawOfALine() {
    #expect(cleanOutput(colour("1;32", "ok") + " done") == "ok done")
    #expect(cleanOutput("\(esc)]0;title\u{07}text\(esc)[2K\(esc)[1Gmore") == "textmore")
    #expect(cleanOutput("Receiving 10%\rReceiving 60%\rReceiving 100%\ndone\r\nnext") == "Receiving 100%\ndone\nnext")
  }

  @Test func aHookReportThatStartsWithABoxGivesTheLinesThatSayWhyNotTheBorder() {
    let message = gitMessage(hookReport)
    #expect(!message.contains(esc) && !message.contains("╔"))
    #expect(message.components(separatedBy: "\n").last == "Commit blocked: fix the problems above")
    #expect(message.contains("src/a.ts: 2 problems"))
  }

  @Test func aLongReportWithoutAnErrorLineShowsItsLastLinesAndAShortOneKeepsItsFirst() {
    let long = (1...30).map { "step \($0) ok" }.joined(separator: "\n") + "\nstep 31 failed"
    let lines = gitMessage(long).components(separatedBy: "\n")
    #expect(lines.count == 6 && lines.last == "step 31 failed")
    #expect(gitMessage("one line\nsecond line\n") == "one line")
  }
}
