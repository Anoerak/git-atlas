import Testing
@testable import GitAtlasKit

@Suite struct ActivitySampleTests {
  @Test func everyKindHasASampleInTheOrderOfSettings() {
    #expect(ActivitySamples.list { _ in true }.map(\.kind) == ActivityKind.allCases)
  }

  @Test func onlyTheKindsThatAreOnAreSampled() {
    #expect(ActivitySamples.list { _ in false }.isEmpty)
    #expect(ActivitySamples.list { $0 == .merged || $0 == .push }.map(\.kind) == [.push, .merged])
  }

  @Test func thePreviewGoesThroughTheSamplesAndWraps() {
    let two = ActivitySamples.list { $0 == .operation || $0 == .push }
    #expect(ActivitySamples.pair(two, step: 0).left?.kind == .operation && ActivitySamples.pair(two, step: 0).right?.kind == .push)
    #expect(ActivitySamples.pair(two, step: 3).left?.kind == .push && ActivitySamples.pair(two, step: 3).right?.kind == .operation)
    #expect(ActivitySamples.pair(Array(two.prefix(1)), step: 7).left?.kind == .operation && ActivitySamples.pair(Array(two.prefix(1)), step: 7).right == nil)
    #expect(ActivitySamples.pair([], step: 2).left == nil)
  }
}
