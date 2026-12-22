import { avatarBaseOf } from '../../core/model/settings.ts'
import { installActionDelegate } from '../dom/actions.ts'
import { byId } from '../dom/template.ts'
import { installTooltips } from '../dom/tooltip.ts'
import { listen, request } from '../rpc.ts'
import { update } from '../state/store.ts'
import { registerActions } from './actions.ts'
import { installDrag } from './drag.ts'
import { installKeys } from './keys.ts'
import { load } from './load.ts'
import { render } from './render.ts'
import { onChange, rb } from './store.ts'

async function start(): Promise<void> {
  const app = byId('rb-app')
  rb.repo = app.dataset.repo ?? ''
  listen(() => undefined)
  installTooltips()
  installActionDelegate()
  registerActions()
  installDrag()
  installKeys()
  onChange(render)
  render()
  const settings = await request('settings', {}).catch(() => null)
  if (settings) update({ avatarBase: avatarBaseOf(settings) })
  await load(app.dataset.onto ?? '')
}

void start()
