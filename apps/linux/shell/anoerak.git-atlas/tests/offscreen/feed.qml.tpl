import QtQuick
import Quickshell
import "__PLUGIN__/Model.js" as Model

// Feed.qml against real files in the state folder: a feed, another one by rename, writes in a row, one past the limit, and what is not
// a regular file. `feed` must follow every one of them and the shell must stay up. Each "no feed" comes after a feed, so that it is
// the file that was read and not the state it was already in. The poll is 30 s until the link steps, so that the FileView and the
// handling of a change during a read are what the earlier steps test. The link steps come last: the FileView follows a link to its
// target and does not see the link itself replaced, so only the poll can tell, and nothing after a link could be told otherwise.
ShellRoot {
  id: root
  property int step: 0
  property int failed: 0
  property var first: __FEED__
  property var second: null
  property var store: null
  property string dir: Quickshell.env("XDG_STATE_HOME") + "/git-atlas"

  FloatingWindow {
    implicitWidth: 200
    implicitHeight: 100
    Item { id: host; anchors.fill: parent }
  }

  function check(name, ok) {
    if (!ok) failed++
    console.log("CHECK " + (ok ? "ok   " : "FAIL ") + name)
  }
  function login() { return root.store.feed ? root.store.feed.login : null }
  // $1 is the state folder, $2 the first feed, $3 the second.
  function sh(script) {
    Quickshell.execDetached(["sh", "-c", script, "sh", root.dir, JSON.stringify(root.first), JSON.stringify(root.second)])
  }
  function put(name) { return 'printf %s "$' + name + '" > "$1/f.tmp"; mv "$1/f.tmp" "$1/feed.json"; ' }

  Timer {
    interval: 700
    repeat: true
    running: true
    onTriggered: {
      if (root.step === 0) {
        root.second = JSON.parse(JSON.stringify(root.first))
        root.second.login = "second-login"
        root.sh('mkdir -p "$1"; ' + root.put("2"))
      } else if (root.step === 1) {
        var component = Qt.createComponent("file://__PLUGIN__/Feed.qml")
        if (component.status !== Component.Ready) { console.log("PREVIEW_ERROR " + component.errorString()); Qt.quit(); return }
        root.store = component.createObject(host)
      } else if (root.step === 2) {
        root.check("a feed that is there when the widget starts is read", root.login() === root.first.login)
        root.sh(root.put("3"))
      } else if (root.step === 3) {
        root.check("a feed written by rename after that is read, not added to the first", root.login() === "second-login")
        root.sh(root.put("2") + root.put("3"))
      } else if (root.step === 4) {
        root.check("two writes in a row end on the last one", root.login() === "second-login")
        // The runner makes every read linger for 0.3 s after it has read, so this second write comes while the first read is running.
        root.sh(root.put("2") + 'sleep 0.15; ' + root.put("3"))
      } else if (root.step === 5) {
        // the second read runs after the first one has ended
      } else if (root.step === 6) {
        root.check("a write that comes while a read is running is read after it", root.login() === "second-login")
        root.sh('{ printf %s "$2"; head -c 5242880 /dev/zero | tr "\\0" " "; } > "$1/f.tmp"; mv "$1/f.tmp" "$1/feed.json"')
      } else if (root.step === 7) {
        root.check("a feed past the limit is not read, though it starts as a good one", root.store.feed === null)
        root.sh(root.put("3"))
      } else if (root.step === 8) {
        root.check("a good feed after that is read again", root.login() === "second-login")
        root.sh('rm "$1/feed.json"; mkfifo "$1/feed.json"')
      } else if (root.step === 9) {
        root.check("a pipe nobody writes to is not a feed, and the shell is still here", root.store.feed === null)
        root.sh('rm "$1/feed.json"; ' + root.put("3"))
      } else if (root.step === 10) {
        root.check("a good feed after a pipe is read again", root.login() === "second-login")
        root.sh('rm "$1/feed.json"')
      } else if (root.step === 11) {
        root.check("no file is no feed", root.store.feed === null)
        root.sh(root.put("2"))
      } else if (root.step === 12) {
        root.check("a feed made again after none is read", root.login() === root.first.login)
        root.sh('rm "$1/feed.json"; mkdir "$1/feed.json"')
      } else if (root.step === 13) {
        root.check("a folder is not a feed", root.store.feed === null)
        root.sh('rmdir "$1/feed.json"; ' + root.put("3"))
      } else if (root.step === 14) {
        root.check("a good feed after a folder is read again", root.login() === "second-login")
        root.sh('printf %s "$2" > "$1/real.json"; rm "$1/feed.json"; ln -s real.json "$1/feed.json"')
      } else if (root.step === 15) {
        root.check("a link to a feed is read", root.login() === root.first.login)
        // The link itself is replaced by a file with another feed: no change reaches the FileView, the next poll has to see it.
        root.store.pollMs = 700
        root.sh(root.put("3"))
      } else if (root.step === 16) {
        // the poll and its read, which lingers 0.3 s
      } else if (root.step === 17) {
        root.check("a file that replaced a link is read by the poll, though no change was seen", root.login() === "second-login")
        root.sh('rm "$1/feed.json"; ln -s /dev/zero "$1/feed.json"')
      } else if (root.step === 18) {
        // the poll again
      } else if (root.step === 19) {
        root.check("a link to an endless device is not a feed", root.store.feed === null)
        console.log("PREVIEW_DONE failed=" + root.failed)
        Qt.quit()
      }
      root.step++
    }
  }
}
