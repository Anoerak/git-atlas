import { systemBoard, SYSTEM_CSS } from './board-system.mjs'
import { widgetsBoard, accentedBoard, WIDGETS_BOARD_CSS } from './board-widgets.mjs'
import { WIDGET_CSS } from './widgets.mjs'
import { notifyBoard, NOTIFY_CSS } from './board-notify.mjs'
import { WINDOW_CSS } from './window.mjs'
import { windowPrsBoard, windowInboxBoard } from './board-window-prs.mjs'
import { windowGraphBoard } from './board-window-graph.mjs'
import { settingsBoard, SETTINGS_CSS } from './board-settings.mjs'

// Boards 7 to 14. Each gets the shared notch CSS plus what only it needs.
export const BOARDS_B = (shared) => [
  ['System-live-activity.dc.html', '7 · What the system draws from the same views', systemBoard(), shared + SYSTEM_CSS],
  ['Widgets.dc.html', '8 · Widgets, full colour', widgetsBoard(), shared + WIDGET_CSS + WIDGETS_BOARD_CSS],
  ['Widgets-accented.dc.html', '9 · Widgets, accented, and controls', accentedBoard(), shared + WIDGET_CSS + WIDGETS_BOARD_CSS],
  ['Notifications.dc.html', '10 · Notifications', notifyBoard(), shared + NOTIFY_CSS],
  ['Window-prs.dc.html', '11 · Window: Pull requests', windowPrsBoard(), shared + WINDOW_CSS],
  ['Window-inbox.dc.html', '12 · Window: Inbox', windowInboxBoard(), shared + WINDOW_CSS],
  ['Window-graph.dc.html', '13 · Window: Graph', windowGraphBoard(), shared + WINDOW_CSS],
  ['Settings.dc.html', '14 · Settings', settingsBoard(), shared + WINDOW_CSS + SETTINGS_CSS],
]
