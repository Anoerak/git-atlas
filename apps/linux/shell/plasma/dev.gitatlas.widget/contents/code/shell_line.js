.pragma library

// A command as one line for the shell the executable engine runs it with: every word in single quotes, so that nothing a user typed
// or a file is called is ever read as shell.
function quote(word) {
  return "'" + String(word).replace(/'/g, "'\\''") + "'"
}

function line(argv) {
  return argv.map(quote).join(" ")
}

if (typeof module !== "undefined") module.exports = { quote: quote, line: line }
