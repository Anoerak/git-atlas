// Runs inside the page. It drives the real UI through its own DOM, the way a user would.
export const PAGE_HELPERS = `
window.ga = {
  wait: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
  ready: () => document.querySelectorAll('[role=option]').length > 5,
  async menu(badgeText, itemText) {
    const badge = [...document.querySelectorAll('.ui-badge')].find((node) => node.textContent.trim() === badgeText)
    if (!badge) throw new Error('No badge ' + badgeText)
    const box = badge.getBoundingClientRect()
    badge.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: box.x + 5, clientY: box.y + 5 }))
    await ga.wait(250)
    const item = [...document.querySelectorAll('[role=menuitem]')].find((node) => node.textContent.includes(itemText))
    if (!item) throw new Error('No menu item ' + itemText)
    item.click()
    await ga.wait(1000)
  },
  row(text) {
    const row = [...document.querySelectorAll('.ui-row[data-hash]')].find((node) => node.textContent.includes(text))
    if (!row) throw new Error('No row ' + text)
    return row
  },
  // Rests the pointer on a commit row, as a user would, and waits for the card.
  async hover(text) {
    const row = ga.row(text)
    const box = row.getBoundingClientRect()
    row.dispatchEvent(new MouseEvent('mouseover', { bubbles: true, clientX: box.x + 240, clientY: box.y + 10 }))
    await ga.wait(1600)
  },
  // Right-clicks a commit row and follows the entries; every entry but the last opens its submenu.
  async rowMenu(text, ...path) {
    const row = ga.row(text)
    const box = row.getBoundingClientRect()
    row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: box.x + 300, clientY: box.y + 10 }))
    await ga.wait(700)
    for (const [index, label] of path.entries()) {
      const item = [...document.querySelectorAll('[role=menuitem]')].find((node) => node.textContent.trim().startsWith(label))
      if (!item) throw new Error('No menu item ' + label)
      if (index < path.length - 1) {
        item.dispatchEvent(new MouseEvent('mouseenter'))
        await ga.wait(300)
      } else {
        item.click()
        await ga.wait(1500)
      }
    }
  },
  // Switches options of the View popover on, then closes it.
  async view(...labels) {
    document.querySelector('[aria-label="View options"]').click()
    await ga.wait(250)
    for (const label of labels) {
      document.querySelector('[role=switch][aria-label="' + label + '"]').click()
      await ga.wait(500)
    }
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await ga.wait(400)
  },
  async tool(label) {
    document.querySelector('[data-action="tools-menu"]').click()
    await ga.wait(250)
    const item = [...document.querySelectorAll('[role=menuitem]')].find((node) => node.textContent.includes(label))
    if (!item) throw new Error('No tool ' + label)
    item.click()
    await ga.wait(1000)
  },
  async tab(label) {
    const tab = [...document.querySelectorAll('[role=tab]')].find((node) => node.textContent.trim().startsWith(label))
    if (!tab) throw new Error('No tab ' + label)
    tab.click()
    await ga.wait(700)
  },
  async search(text, mode) {
    const input = document.querySelector('[data-slot=search]')
    input.focus()
    await ga.wait(300)
    const select = document.querySelector('select[data-slot=search-mode]')
    if (select) {
      select.value = mode
      select.dispatchEvent(new Event('change', { bubbles: true }))
    }
    input.value = text
    input.dispatchEvent(new Event('input', { bubbles: true }))
    await ga.wait(1500)
  },
  async hit(index) {
    document.querySelectorAll('.ui-hit')[index].click()
    await ga.wait(900)
  },
  async press(action) {
    document.querySelector('[data-action=' + action + ']').click()
    await ga.wait(1000)
  },
}
`
