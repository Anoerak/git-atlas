import Testing

@testable import GitAtlasKit

struct PinTests {
  @Test func theNewestPinComesFirst() {
    var pins = settingPin([], hash: "a", subject: "A", note: "", now: 1_000)
    pins = settingPin(pins, hash: "b", subject: "B", note: "later", now: 2_000)
    #expect(pins.map(\.hash) == ["b", "a"])
    #expect(pins[0].note == "later")
  }

  @Test func twoPinsInOneMillisecondKeepTheirOrder() {
    var pins = settingPin([], hash: "a", subject: "A", note: "", now: 5_000)
    pins = settingPin(pins, hash: "b", subject: "B", note: "", now: 5_000)
    #expect(pins.map(\.hash) == ["b", "a"])
    #expect(pins[0].time > pins[1].time)
  }

  @Test func editingANoteKeepsThePinWhereItWas() {
    var pins = settingPin([], hash: "a", subject: "A", note: "", now: 1_000)
    pins = settingPin(pins, hash: "b", subject: "B", note: "", now: 2_000)
    pins = settingPin(pins, hash: "a", subject: "A", note: "why", now: 9_000)
    #expect(pins.map(\.hash) == ["b", "a"])
    #expect(pins[1].note == "why")
    #expect(pins[1].time == 1_000)
  }

  @Test func aNilNoteRemovesThePin() {
    var pins = settingPin([], hash: "a", subject: "A", note: "", now: 1_000)
    pins = settingPin(pins, hash: "b", subject: "B", note: "", now: 2_000)
    pins = settingPin(pins, hash: "b", subject: "B", note: nil, now: 3_000)
    #expect(pins.map(\.hash) == ["a"])
    #expect(settingPin(pins, hash: "zzz", subject: "", note: nil, now: 4_000) == pins)
  }
}

struct BranchVisibilityTests {
  private let all = ["main", "dev", "origin/main"]

  @Test func hidingOneBranchKeepsTheOthers() {
    #expect(togglingBranch(.all, "dev", among: all) == .only(["main", "origin/main"]))
  }

  @Test func showingTheLastHiddenBranchGoesBackToAll() {
    #expect(togglingBranch(.only(["main", "origin/main"]), "dev", among: all) == .all)
  }

  @Test func hidingEveryBranchLeavesAnEmptyList() {
    var filter = BranchFilter.all
    for name in all { filter = togglingBranch(filter, name, among: all) }
    #expect(filter == .only([]))
    #expect(!isBranchVisible(filter, "main"))
  }

  @Test func visibilityFollowsTheList() {
    #expect(isBranchVisible(.all, "anything"))
    #expect(isBranchVisible(.only(["dev"]), "dev"))
    #expect(!isBranchVisible(.only(["dev"]), "main"))
  }
}
