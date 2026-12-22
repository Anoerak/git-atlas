import type { SettingKey } from '../../core/model/settings.ts'
import { GRAPH_COLUMNS } from '../../core/model/settings.ts'
import type { SettingRowId } from '../../core/settings/catalog.ts'
import { state } from '../state/store.ts'
import { savePrefsPatch, toggleFilter, toggleFirstParent } from './prefs.ts'
import { changeSetting, chooseCopilotModel, chooseStartRepo } from './settings.ts'
import { addTag, chooseHost, chooseSections, hostChoice, isTagRow, setTags } from './settings-tags.ts'

const BRANCH_LIST = { auto: null, shown: false, hidden: true } as const

// What a row of the settings panel currently holds.
export function valueOf(id: SettingRowId): unknown {
  switch (id) {
    case 'remotes':
    case 'tags':
    case 'stashes':
      return state.prefs.filter[id]
    case 'firstParent':
      return state.prefs.filter.firstParent === true
    case 'collapseRuns':
    case 'runLength':
    case 'separators':
    case 'fileView':
      return state.prefs[id]
    case 'branchList':
      return state.prefs.refsCollapsed === null ? 'auto' : state.prefs.refsCollapsed ? 'hidden' : 'shown'
    case 'foldBelow':
      return state.prefs.refsFoldBelow
    case 'startRepo':
      return state.prefs.startRepo
    case 'prHost':
      return hostChoice(state.settings.prHost)
    default:
      return state.settings[id]
  }
}

// What a row does with a new value: a view preference for this workspace, or a VS Code setting.
export function apply(id: SettingRowId, value: unknown): void {
  switch (id) {
    case 'remotes':
    case 'tags':
    case 'stashes':
      toggleFilter(id)
      return
    case 'firstParent':
      toggleFirstParent()
      return
    case 'collapseRuns':
    case 'runLength':
    case 'separators':
    case 'fileView':
      savePrefsPatch({ [id]: value })
      return
    case 'branchList':
      savePrefsPatch({ refsCollapsed: BRANCH_LIST[value as keyof typeof BRANCH_LIST] })
      return
    case 'foldBelow':
      savePrefsPatch({ refsFoldBelow: value as number })
      return
    case 'startRepo':
      void chooseStartRepo()
      return
    case 'prHost':
      void chooseHost(value as string)
      return
    case 'prSections':
      void chooseSections(value as string[])
      return
    case 'copilotModel':
      void chooseCopilotModel()
      return
    case 'columns':
      void changeSetting({ key: 'columns', value: GRAPH_COLUMNS.filter((column) => (value as string[]).includes(column)) })
      return
    default:
      if (isTagRow(id)) void (value === null ? addTag(id) : setTags(id, value as string[]))
      else void changeSetting({ key: id as SettingKey, value } as Parameters<typeof changeSetting>[0])
  }
}
