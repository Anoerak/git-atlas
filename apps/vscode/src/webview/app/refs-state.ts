import { refsCollapsed } from '../../core/model/refs-panel.ts'
import { state } from '../state/store.ts'

// An explicit choice wins; otherwise the navigator folds when the page is narrower than the width in the preferences.
export const refsAreCollapsed = (): boolean => refsCollapsed(state.prefs.refsCollapsed, state.width >= state.prefs.refsFoldBelow)
