// The keys of the open notch, as the card of the Linux app takes them. Return stays with the lists, and so do the arrows outside Changes.
public enum NotchKey: Equatable, Sendable {
  case tab(Int)
  case tabStep(Int)
  case move(Int)
  case toggleStage, stageAll, unstageAll
  case commitBox
  case done, mute
  case nextRepository
}

// `typed` is what one key press wrote, without Command, Control or Option.
public func notchKey(_ typed: String, keyCode: UInt16? = nil) -> NotchKey? {
  // The first four keys of the number row are read by position: on a French keyboard they type & é " and ' unshifted.
  if let keyCode, let tab = [18, 19, 20, 21].firstIndex(of: keyCode) { return .tab(tab) }
  return switch typed {
  case "1", "2", "3", "4": .tab(Int(typed)! - 1)
  case "h": .tabStep(-1)
  case "l": .tabStep(1)
  // What AppKit puts in a press of the down and up arrows.
  case "\u{F701}": .move(1)
  case "\u{F700}": .move(-1)
  case " ": .toggleStage
  case "a": .stageAll
  case "A": .unstageAll
  case "c": .commitBox
  case "d": .done
  case "m": .mute
  case "r": .nextRepository
  default: nil
  }
}

// Where a list goes when it has `count` rows and the highlight is on `index`: it stops at both ends, and starts at the first.
public func highlightStep(_ index: Int?, by step: Int, count: Int) -> Int? {
  guard count > 0 else { return nil }
  guard let index else { return 0 }
  return min(max(index + step, 0), count - 1)
}
