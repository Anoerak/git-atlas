import { FOOTER_LINKS, SETTING_SECTIONS, visibleRows } from '../../core/settings/catalog.ts'
import type { SettingRow, SettingRowId } from '../../core/settings/catalog.ts'
import { apply, valueOf } from '../app/settings-values.ts'
import { byId, cloneTemplate, setText, slot } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'
import { createControl } from './settings-controls.ts'
import { overviewNotice } from './settings-overview.ts'
import type { BoundControl } from './settings-controls.ts'

interface BuiltRow {
  row: SettingRow
  element: HTMLElement
  control: BoundControl
}

function buildRow(row: SettingRow): BuiltRow {
  const element = cloneTemplate('t-set-row')
  setText(element, 'label', row.label)
  const hint = slot(element, 'hint')
  hint.hidden = !row.hint
  hint.textContent = row.hint ?? ''
  element.classList.toggle('ui-set-row--stacked', row.stacked === true)
  const control = createControl(row.control, (value) => apply(row.id, value))
  slot(element, 'control').append(control.element)
  return { row, element, control }
}

function buildFooter(foot: HTMLElement, wide: boolean): void {
  foot.replaceChildren(
    ...FOOTER_LINKS.filter((link) => link.only === undefined || (link.only === 'wide') === wide).map((link) => {
      const button = cloneTemplate('t-set-link')
      button.textContent = link.label
      button.dataset.action = link.action
      return button
    }),
  )
}

// Rows that depend on another row are dimmed and locked until it has the value they need.
function enabled(row: SettingRow): boolean {
  return !row.enabledWhen || valueOf(row.enabledWhen.row) === row.enabledWhen.equals
}

export function initSettingsPanel(): void {
  const host = byId('settings-host')
  host.replaceChildren(cloneTemplate('t-settings'))
  const body = slot(host, 'body')
  let built = new Map<SettingRowId, BuiltRow>()

  // The rows depend on the layout and on how many repositories are open; their values are refreshed in `sync`.
  const build = () => {
    const wide = state.mode === 'wide'
    built = new Map()
    const nodes: HTMLElement[] = []
    for (const section of SETTING_SECTIONS) {
      const rows = visibleRows(section, wide, state.repos.length > 1)
      if (rows.length === 0) continue
      const heading = cloneTemplate('t-set-section')
      setText(heading, 'title', section.title)
      setText(heading, 'scope', section.scope)
      nodes.push(heading)
      for (const row of rows) {
        const item = buildRow(row)
        built.set(row.id, item)
        nodes.push(item.element)
      }
    }
    const notice = overviewNotice()
    body.replaceChildren(...(notice ? [notice] : []), ...nodes)
    buildFooter(slot(host, 'foot'), wide)
    sync()
  }

  const sync = () => {
    for (const { row, element, control } of built.values()) {
      const on = enabled(row)
      element.classList.toggle('is-off', !on)
      control.set(valueOf(row.id), on)
    }
  }

  watch(['mode', 'ready'], build)
  // The notice about PR Overview comes and goes with the data; the rows keep their place.
  watch(['pr'], () => {
    body.querySelector('.ui-set-notice')?.remove()
    const notice = overviewNotice()
    if (notice) body.prepend(notice)
  })
  watch(['repos'], () => {
    if (built.has('startRepo') !== state.repos.length > 1) build()
    else sync()
  })
  watch(['settings', 'prefs', 'repo'], sync)
  build()
}
