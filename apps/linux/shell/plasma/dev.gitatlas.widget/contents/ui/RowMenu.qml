import QtQuick
import QtQuick.Controls as QQC

// The menu of a row, shown at the pointer: the entries Model.js builds for a pull request, a thread, a commit or a file (open, copy,
// done, stage). It only lists them; what an entry runs is the popup's business, through `picked`.
QQC.Menu {
  id: menu

  signal picked(var entry)

  Component { id: itemComponent; QQC.MenuItem {} }
  Component { id: separatorComponent; QQC.MenuSeparator {} }

  function clear() {
    while (menu.count > 0) menu.removeItem(menu.itemAt(0))
  }

  function add(entry) {
    var item = itemComponent.createObject(menu.contentItem, { text: entry.label })
    item.triggered.connect(function () { menu.picked(entry) })
    menu.addItem(item)
  }

  // A list with nothing in it opens nothing: a pull request with no address has no entries at all.
  function show(entries) {
    clear()
    for (var i = 0; i < entries.length; i++) {
      if (entries[i].separator) menu.addItem(separatorComponent.createObject(menu.contentItem))
      else add(entries[i])
    }
    if (menu.count > 0) menu.popup()
  }
}
