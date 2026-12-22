import * as vscode from 'vscode'
import type { RefsData } from '../../core/model/ref.ts'
import type { PickRequest } from '../../core/protocol/messages.ts'
import { readRefs } from '../git/read-refs.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import { askText } from '../ui/prompts.ts'

interface RefItem extends vscode.QuickPickItem {
  value: string
}

const separator = (label: string): vscode.QuickPickItem => ({ label, kind: vscode.QuickPickItemKind.Separator })

function refItems(data: RefsData, exclude: string | null, includeHead: boolean): vscode.QuickPickItem[] {
  const item = (name: string, icon: string, description?: string): RefItem => ({ label: name, description, value: name, iconPath: new vscode.ThemeIcon(icon) })
  const keep = <T extends { name: string }>(refs: T[]) => refs.filter((ref) => ref.name !== exclude)
  return [
    ...(includeHead ? [item('HEAD', 'target', data.head.name ?? 'detached')] : []),
    separator('Branches'),
    ...keep(data.branches).map((ref) => item(ref.name, 'git-branch', ref.current ? 'current' : undefined)),
    ...(data.remotes.length > 0 ? [separator('Remotes')] : []),
    ...keep(data.remotes).map((ref) => item(ref.name, 'cloud')),
    ...(data.tags.length > 0 ? [separator('Tags')] : []),
    ...keep(data.tags).map((ref) => item(ref.name, 'tag')),
  ]
}

async function pickRef(registry: RepoRegistry, repoId: string, title: string, exclude: string | null): Promise<string | null> {
  const data = await readRefs(registry.require(repoId).git)
  const picked = await vscode.window.showQuickPick(refItems(data, exclude, true), { title, matchOnDescription: true, placeHolder: 'Branch, remote branch or tag' })
  return (picked as RefItem | undefined)?.value ?? null
}

async function pickBranches(registry: RepoRegistry, repoId: string, selected: string[]): Promise<string[] | null> {
  const data = await readRefs(registry.require(repoId).git)
  const chosen = new Set(selected)
  const items = [...data.branches, ...data.remotes].map((ref): RefItem => ({ label: ref.name, value: ref.name, picked: chosen.has(ref.name), iconPath: new vscode.ThemeIcon(ref.kind === 'remote' ? 'cloud' : 'git-branch') }))
  const picked = await vscode.window.showQuickPick(items, { canPickMany: true, title: 'Show these branches', placeHolder: 'Select none to show everything' })
  return picked ? picked.map((item) => item.value) : null
}

async function pickRepo(registry: RepoRegistry): Promise<string | null> {
  const repos = registry.all()
  if (repos.length <= 1) return repos[0]?.id ?? null
  const items = repos.map((repo) => ({ label: repo.name, description: repo.id, value: repo.id }))
  const picked = await vscode.window.showQuickPick(items, { placeHolder: 'Select a repository' })
  return picked?.value ?? null
}

async function pickStartRepo(registry: RepoRegistry): Promise<string | null> {
  const last: RefItem = { label: 'Last used repository', description: 'The one you used before VS Code closed', value: '', iconPath: new vscode.ThemeIcon('history') }
  const repos = registry.all().map((repo): RefItem => ({ label: repo.name, description: repo.id, value: repo.id, iconPath: new vscode.ThemeIcon('repo') }))
  const picked = await vscode.window.showQuickPick([last, separator('Repositories'), ...repos], { title: 'Open with', placeHolder: 'The repository to show when VS Code starts' })
  return (picked as RefItem | undefined)?.value ?? null
}

async function pickCopilotModel(): Promise<string | null> {
  const auto: RefItem = { label: 'Automatic', description: 'The first model Copilot offers', value: '', iconPath: new vscode.ThemeIcon('sparkle') }
  const models = await vscode.lm.selectChatModels({ vendor: 'copilot' })
  const items = models.map((model): RefItem => ({ label: model.name, description: model.family, value: model.family, iconPath: new vscode.ThemeIcon('hubot') }))
  const picked = await vscode.window.showQuickPick([auto, ...(items.length > 0 ? [separator('Copilot models')] : []), ...items], { title: 'Copilot model for commit messages', placeHolder: models.length === 0 ? 'Copilot offers no models right now. Automatic is used when it does' : 'Choose the model' })
  return (picked as RefItem | undefined)?.value ?? null
}

async function pickText(request: Extract<PickRequest, { kind: 'text' }>): Promise<string | null> {
  const text = await askText({ prompt: request.prompt, value: request.value, placeHolder: request.placeHolder })
  return text === undefined ? null : text.trim()
}

export function handlePick(registry: RepoRegistry, repoId: string, request: PickRequest): Promise<string | string[] | null> {
  if (request.kind === 'repo') return pickRepo(registry)
  if (request.kind === 'text') return pickText(request)
  if (request.kind === 'startRepo') return pickStartRepo(registry)
  if (request.kind === 'copilotModel') return pickCopilotModel()
  if (request.kind === 'branches') return pickBranches(registry, repoId, request.selected)
  return pickRef(registry, repoId, request.title, request.exclude)
}
