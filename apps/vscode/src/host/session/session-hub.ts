import type { EventMessage } from '../../core/protocol/messages.ts'
import type { WebviewHost } from './webview-host.ts'

// Every open webview (side bar view and editor tab) gets the same events.
export class SessionHub {
  private readonly hosts = new Set<WebviewHost>()

  add(host: WebviewHost): void {
    this.hosts.add(host)
  }

  remove(host: WebviewHost): void {
    this.hosts.delete(host)
    host.dispose()
  }

  broadcast(event: EventMessage): void {
    for (const host of this.hosts) host.post(event)
  }
}
