import Testing
@testable import GitAtlasKit

@Suite struct NotchKeyTests {
  @Test func theNumberRowPicksATabWhateverItTypes() {
    #expect(notchKey("&", keyCode: 18) == .tab(0))
    #expect(notchKey("'", keyCode: 21) == .tab(3))
    #expect(notchKey("2", keyCode: 84) == .tab(1))
    #expect(notchKey("&") == nil)
  }

  @Test func theDigitsPickATabAndTheLettersAct() {
    #expect(notchKey("1") == .tab(0))
    #expect(notchKey("4") == .tab(3))
    #expect(notchKey("h") == .tabStep(-1))
    #expect(notchKey("l") == .tabStep(1))
    #expect(notchKey(" ") == .toggleStage)
    #expect(notchKey("a") == .stageAll)
    #expect(notchKey("A") == .unstageAll)
    #expect(notchKey("c") == .commitBox)
    #expect(notchKey("r") == .nextRepository)
    #expect(notchKey("\u{F701}") == .move(1))
    #expect(notchKey("\u{F700}") == .move(-1))
  }

  @Test func otherKeysAreLeftAlone() {
    for typed in ["5", "0", "x", "C", "", "\r", "\u{1b}", "12"] { #expect(notchKey(typed) == nil) }
  }

  @Test func theHighlightStopsAtBothEnds() {
    #expect(highlightStep(nil, by: 1, count: 3) == 0)
    #expect(highlightStep(0, by: -1, count: 3) == 0)
    #expect(highlightStep(2, by: 1, count: 3) == 2)
    #expect(highlightStep(1, by: 1, count: 3) == 2)
    // The row under the highlight went away with a stage: the one that took its place keeps it.
    #expect(highlightStep(5, by: 0, count: 3) == 2)
    #expect(highlightStep(0, by: 0, count: 0) == nil)
  }
}
