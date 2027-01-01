.pragma library

// Tones that keep the contrast WCAG 2.1 asks for on the opaque ground the widget paints: 4.5 to 1 for text, 3 to 1 for the lines
// of the graph and the borders that mean something. A colour is {r, g, b} with parts from 0 to 1, as a QML colour has them.

var TEXT = 4.5
var DIM = 6
var SHAPE = 3
// The raised surfaces, as shares of the text colour laid over the ground, and the wash of a tint behind a badge of its own colour.
var WASH = 0.06
var LIFT = 0.10
var BADGE = 0.16
// The strongest wash of its tint that a chip puts behind its text (Chip.qml).
var CHIP = 0.22

function hex(value) {
  return { r: (value >> 16 & 255) / 255, g: (value >> 8 & 255) / 255, b: (value & 255) / 255 }
}

// `to` laid over `from` at the share `t`, in whole 8 bit steps so that what is measured is what is drawn.
function mix(from, to, t) {
  function part(a, b) { return Math.round((a + (b - a) * t) * 255) / 255 }
  return { r: part(from.r, to.r), g: part(from.g, to.g), b: part(from.b, to.b) }
}

function luminance(colour) {
  function linear(v) { return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4) }
  return 0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b)
}

function contrast(a, b) {
  var x = luminance(a), y = luminance(b)
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05)
}

// `colour`, moved toward `end` only as far as it takes to reach `least` against every ground that `grounds` names for it.
function reach(colour, end, least, grounds) {
  var moved = colour
  for (var step = 0; step <= 100; step++) {
    moved = mix(colour, end, step / 100)
    if (grounds(moved).every(function (ground) { return contrast(moved, ground) >= least })) break
  }
  return moved
}

var last = { key: "", made: null }

// From the colours of the theme {ground, text, accent, alert, running, ok} to those of the widget. Every chip asks, so the answer
// for the same theme is kept.
function tones(theme) {
  var key = [theme.ground, theme.text, theme.accent, theme.alert, theme.running, theme.ok]
    .map(function (c) { return c.r + "," + c.g + "," + c.b }).join(";")
  if (key === last.key) return last.made

  var ground = mix(theme.ground, theme.ground, 0)
  var white = hex(0xffffff), black = hex(0x000000)
  var end = contrast(white, ground) >= contrast(black, ground) ? white : black
  function surfaces(text) { return [ground, mix(ground, text, WASH), mix(ground, text, LIFT)] }
  // No tint washes a chip further from the ground than the far end itself would.
  var text = reach(theme.text, end, TEXT, function (moved) { return surfaces(moved).concat([mix(ground, end, CHIP)]) })
  var raised = surfaces(text)
  function on() { return raised }
  function tint(colour) {
    return reach(colour, end, TEXT, function (moved) { return raised.concat([mix(ground, moved, BADGE)]) })
  }
  function shape(colour) { return reach(colour, end, SHAPE, on) }

  var accent = tint(theme.accent), running = tint(theme.running), ok = tint(theme.ok)
  last = { key: key, made: {
    ground: ground,
    text: text,
    // The Omarchy widget's muted tones, its text darkened by 1.45 and 2.1, are these two shares of the way from a dark ground.
    dim: reach(mix(ground, text, 0.64), text, DIM, on),
    faint: reach(mix(ground, text, 0.39), text, TEXT, on),
    edge: reach(mix(ground, text, 0.3), text, SHAPE, on),
    accent: accent,
    alert: tint(theme.alert),
    running: running,
    ok: ok,
    lanes: [accent, shape(hex(0x7aa2f7)), ok, running, shape(hex(0xc099ff)), shape(hex(0x7dcfff))]
  } }
  return last.made
}

if (typeof module !== "undefined") module.exports = { tones: tones, contrast: contrast, mix: mix, hex: hex, WASH: WASH, LIFT: LIFT, BADGE: BADGE, CHIP: CHIP }
