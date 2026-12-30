// Stands in for the vscode module so the real host code runs under node in the smoke test.
// `many` answers a multi-select picker with the indexes to tick.
// `choices` answers a question with several buttons: the label to press, null to dismiss it, or nothing to press the first.
export const answers: { confirm: boolean[]; texts: (string | undefined)[]; picks: number[]; many: number[][]; choices: (string | null)[] } = { confirm: [], texts: [], picks: [], many: [], choices: [] }
export const recorded: { clipboard: string[]; opened: string[]; documents: string[]; validation: (string | null)[]; commands: string[]; dialogs: { message: string; detail: string }[]; warnings: { message: string; detail: string }[] } = {
  clipboard: [],
  opened: [],
  documents: [],
  validation: [],
  commands: [],
  dialogs: [],
  warnings: [],
}

interface InputOptions {
  validateInput?: (value: string) => Promise<string | null> | string | null
}

interface PickItem {
  label: string
}

interface PickOptions {
  canPickMany?: boolean
}

interface UriLike {
  fsPath: string
  path: string
  query: string
  scheme: string
  toString(): string
}

const makeUri = (scheme: string, path: string, query = ''): UriLike => ({
  fsPath: path,
  path,
  query,
  scheme,
  toString: () => (scheme === 'file' ? `file://${path}` : `${scheme}://${path}${query ? `?${query}` : ''}`),
})

export const outputLog: string[] = []

export const window = {
  createOutputChannel(): { appendLine(text: string): void; show(): void } {
    return { appendLine: (text) => outputLog.push(text), show: () => undefined }
  },
  showWarningMessage(message: string, options: { detail?: string }, action: string): Promise<string | undefined> {
    recorded.warnings.push({ message, detail: options.detail ?? '' })
    return Promise.resolve((answers.confirm.shift() ?? true) ? action : undefined)
  },
  showInformationMessage(message: string, options: { detail?: string }, ...actions: string[]): Promise<string | undefined> {
    recorded.dialogs.push({ message, detail: options.detail ?? '' })
    const choice = answers.choices.shift()
    return Promise.resolve(choice === null ? undefined : (choice ?? actions[0]))
  },
  withProgress<T>(_options: unknown, task: (progress: { report(): void }, token: { isCancellationRequested: boolean }) => Promise<T>): Promise<T> {
    return task({ report: () => undefined }, { isCancellationRequested: lmScript.cancel })
  },
  async showInputBox(options: InputOptions): Promise<string | undefined> {
    const value = answers.texts.shift()
    if (value === undefined) return undefined
    const error = options.validateInput ? await options.validateInput(value) : null
    recorded.validation.push(error)
    return error ? undefined : value
  },
  activeTextEditor: undefined,
  showQuickPick(items: PickItem[], options: PickOptions = {}): Promise<PickItem | PickItem[] | undefined> {
    if (options.canPickMany) {
      const ticked = answers.many.shift()
      return Promise.resolve(ticked ? ticked.map((index) => items[index]!) : undefined)
    }
    const index = answers.picks.shift()
    return Promise.resolve(index === undefined ? undefined : items[index])
  },
  showTextDocument(uri: UriLike): Promise<void> {
    recorded.documents.push(uri.fsPath)
    return Promise.resolve()
  },
}

export const env = {
  clipboard: {
    writeText(text: string): Promise<void> {
      recorded.clipboard.push(text)
      return Promise.resolve()
    },
  },
  openExternal(uri: UriLike): Promise<boolean> {
    recorded.opened.push(uri.toString())
    return Promise.resolve(true)
  },
}

export const Uri = {
  file: (path: string): UriLike => makeUri('file', path),
  parse: (value: string): UriLike => ({ ...makeUri('https', value), toString: () => value }),
  from: (parts: { scheme: string; path: string; query?: string }): UriLike => makeUri(parts.scheme, parts.path, parts.query),
  joinPath: (base: UriLike, ...parts: string[]): UriLike => makeUri(base.scheme, [base.path, ...parts].join('/'), base.query),
}

export const ConfigurationTarget = { Global: 1, Workspace: 2, WorkspaceFolder: 3 }

// Settings by target; a workspace value wins over a user value, as in VS Code.
export const configStore = { global: new Map<string, unknown>(), workspace: new Map<string, unknown>() }

const storeOf = (target: number): Map<string, unknown> => (target === ConfigurationTarget.Workspace ? configStore.workspace : configStore.global)

export const workspace = {
  getConfiguration(section: string) {
    const full = (name: string) => `${section}.${name}`
    return {
      // PAGE_SIZE lets the UI harness start with a short graph, to try loading more history.
      get<T>(name: string, fallback?: T): T | undefined {
        const key = full(name)
        for (const map of [configStore.workspace, configStore.global]) if (map.has(key)) return map.get(key) as T
        return key === 'gitAtlas.graph.pageSize' && process.env.PAGE_SIZE ? (Number(process.env.PAGE_SIZE) as T) : fallback
      },
      inspect: (name: string) => ({ workspaceValue: configStore.workspace.get(full(name)), globalValue: configStore.global.get(full(name)) }),
      update(name: string, value: unknown, target: number): Promise<void> {
        const map = storeOf(target)
        if (value === undefined) map.delete(full(name))
        else map.set(full(name), value)
        return Promise.resolve()
      },
    }
  },
}

export const commands = {
  executeCommand(name: string): Promise<undefined> {
    recorded.commands.push(name)
    return Promise.resolve(undefined)
  },
}

export const QuickPickItemKind = { Separator: -1, Default: 0 }

export class ThemeIcon {
  readonly id: string

  constructor(id: string) {
    this.id = id
  }
}

export class EventEmitter<T> {
  private readonly listeners = new Set<(value: T) => void>()

  readonly event = (listener: (value: T) => void): { dispose(): void } => {
    this.listeners.add(listener)
    return { dispose: () => void this.listeners.delete(listener) }
  }

  fire(value: T): void {
    for (const listener of this.listeners) listener(value)
  }

  dispose(): void {
    this.listeners.clear()
  }
}

export const ProgressLocation = { SourceControl: 1, Window: 10, Notification: 15 }

// What the language model API answers: scripted per test. `prompts` collects what was sent and `used` the family that was asked.
export interface FakeModel {
  id: string
  name: string
  vendor: string
  family: string
  maxInputTokens: number
  sendRequest(messages: { content: string }[]): Promise<{ text: AsyncIterable<string> }>
}

export const lmScript: { models: FakeModel[]; reply: string | Error; prompts: string[]; used: string[]; cancel: boolean } = { models: [], reply: '', prompts: [], used: [], cancel: false }

export function fakeModel(family: string, maxInputTokens = 100_000): FakeModel {
  return {
    id: `copilot-${family}`,
    name: family.toUpperCase(),
    vendor: 'copilot',
    family,
    maxInputTokens,
    sendRequest(messages) {
      lmScript.prompts.push(messages[0]!.content)
      lmScript.used.push(family)
      const reply = lmScript.reply
      if (reply instanceof Error) return Promise.reject(reply)
      return Promise.resolve({
        text: (async function* () {
          for (const part of reply.match(/[\s\S]{1,40}/g) ?? []) yield part
        })(),
      })
    },
  }
}

export const lm = { selectChatModels: (selector: { vendor?: string } = {}): Promise<FakeModel[]> => Promise.resolve(lmScript.models.filter((model) => !selector.vendor || model.vendor === selector.vendor)) }

export const LanguageModelChatMessage = { User: (content: string): { role: 'user'; content: string } => ({ role: 'user', content }) }

export class LanguageModelError extends Error {
  readonly code: string

  constructor(message: string, code: string) {
    super(message)
    this.code = code
  }

  static NoPermissions(message = ''): LanguageModelError {
    return new LanguageModelError(message, 'NoPermissions')
  }

  static Blocked(message = ''): LanguageModelError {
    return new LanguageModelError(message, 'Blocked')
  }

  static NotFound(message = ''): LanguageModelError {
    return new LanguageModelError(message, 'NotFound')
  }
}

// No other extension is installed and nobody is signed in to GitHub, unless a test says otherwise.
export const extensions = { getExtension: (_id: string): undefined => undefined }
export const authentication = { getSession: (): Promise<undefined> => Promise.resolve(undefined) }
