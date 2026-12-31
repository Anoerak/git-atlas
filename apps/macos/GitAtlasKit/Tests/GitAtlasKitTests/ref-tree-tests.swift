import Testing
@testable import GitAtlasKit

@Suite struct RefTreeTests {
  private func shape(_ names: [String], closed: Set<String> = []) -> [String] {
    refTree(names, closed: closed).map { line in
      let pad = String(repeating: "  ", count: line.depth)
      switch line.item {
      case .folder(_, let count): return "\(pad)\(line.label)/ (\(count))"
      case .name(let index): return "\(pad)\(line.label) #\(index)"
      }
    }
  }

  @Test func aSharedPartIsAFolderAndNamesWithNoneStayAtTheTop() {
    let shown = shape(["main", "feature/b", "feature/a", "feature/x/y", "dev"])
    #expect(shown == ["feature/ (3)", "  x/ (1)", "    y #3", "  a #2", "  b #1", "dev #4", "main #0"])
  }

  @Test func foldersComeBeforeNamesAndBothIgnoreCase() {
    let shown = shape(["Zed", "alpha", "Beta/one", "alpha2/two", "beta/three"])
    #expect(shown == ["alpha2/ (1)", "  two #3", "Beta/ (1)", "  one #2", "beta/ (1)", "  three #4", "alpha #1", "Zed #0"])
  }

  @Test func aClosedFolderKeepsItsCountAndShowsNothingBelow() {
    let shown = shape(["a/b/c", "a/d", "e"], closed: ["a"])
    #expect(shown == ["a/ (2)", "e #2"])
    #expect(shape(["a/b/c", "a/d"], closed: ["a/b"]) == ["a/ (2)", "  b/ (1)", "  d #1"])
  }

  @Test func oddNamesDoNoHarm() {
    #expect(refTree([]).isEmpty)
    #expect(shape(["/", "a//b", ""]) == ["a/ (1)", "  b #1", " #2", "/ #0"])
  }
}
