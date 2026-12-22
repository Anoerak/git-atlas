import { isEvent, isResponse } from '../core/protocol/messages.ts'
import type { EventMessage, RequestMap, RequestMessage, RequestType } from '../core/protocol/messages.ts'
import { vscodeApi } from './vscode-api.ts'

interface Pending {
  resolve: (value: unknown) => void
  reject: (error: Error) => void
}

const pending = new Map<number, Pending>()
let nextId = 1

export function request<T extends RequestType>(type: T, params: RequestMap[T]['params']): Promise<RequestMap[T]['result']> {
  const id = nextId++
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve: resolve as (value: unknown) => void, reject })
    vscodeApi.postMessage({ id, type, params } as RequestMessage)
  })
}

export function listen(onEvent: (event: EventMessage) => void): void {
  window.addEventListener('message', (message: MessageEvent<unknown>) => {
    const data = message.data
    if (isResponse(data)) {
      const entry = pending.get(data.id)
      pending.delete(data.id)
      if (entry) data.ok ? entry.resolve(data.result) : entry.reject(new Error(data.error))
    } else if (isEvent(data)) onEvent(data)
  })
}
