import { NEWS_KINDS } from './news.ts'
import type { NewsKind } from './news.ts'

export const SECTION_IDS = ['mine', 'review', 'waiting', 'drafts', 'old'] as const
export type SectionId = (typeof SECTION_IDS)[number]
export const DEFAULT_SECTION_ORDER: readonly SectionId[] = SECTION_IDS
export type ShowAuthor = 'review' | 'always' | 'never'

export interface Settings {
  repos: string[]
  excludeRepos: string[]
  orgs: string[]
  autoDetect: boolean
  autoDetectAllRemotes: boolean
  host: string
  sections: SectionId[]
  staleDays: number
  refreshIntervalMinutes: number
  showAuthor: ShowAuthor
  statusBar: boolean
  ignoreBots: boolean
  notificationsEnabled: boolean
  notifyEnabled: boolean
  notifyEvents: NewsKind[]
}

export type RawSettings = { [Key in keyof Settings]?: unknown }

const SHOW_AUTHOR_VALUES: readonly string[] = ['review', 'always', 'never']

function isSectionId(value: unknown): value is SectionId {
  return SECTION_IDS.some((id) => id === value)
}

function readStrings(value: unknown): string[] {
  if (!Array.isArray(value)) return []
  return value.filter((item): item is string => typeof item === 'string').map((item) => item.trim()).filter(Boolean)
}

function readSections(value: unknown, fallback: SectionId[]): SectionId[] {
  if (!Array.isArray(value)) return fallback
  return [...new Set(value.filter(isSectionId))]
}

function readNewsKinds(value: unknown): NewsKind[] {
  if (!Array.isArray(value)) return [...NEWS_KINDS]
  return NEWS_KINDS.filter((kind) => value.includes(kind))
}

function readNumber(value: unknown, fallback: number, minimum: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback
  return Math.max(minimum, Math.floor(value))
}

function readBoolean(value: unknown, fallback: boolean): boolean {
  return typeof value === 'boolean' ? value : fallback
}

export function normalizeSettings(raw: RawSettings): Settings {
  const showAuthor = SHOW_AUTHOR_VALUES.find((candidate) => candidate === raw.showAuthor)
  return {
    repos: readStrings(raw.repos),
    excludeRepos: readStrings(raw.excludeRepos),
    orgs: readStrings(raw.orgs),
    autoDetect: readBoolean(raw.autoDetect, true),
    autoDetectAllRemotes: readBoolean(raw.autoDetectAllRemotes, false),
    host: typeof raw.host === 'string' ? raw.host.trim() : '',
    sections: readSections(raw.sections, [...DEFAULT_SECTION_ORDER]),
    staleDays: readNumber(raw.staleDays, 30, 1),
    refreshIntervalMinutes: readNumber(raw.refreshIntervalMinutes, 5, 0),
    showAuthor: showAuthor === 'always' || showAuthor === 'never' ? showAuthor : 'review',
    statusBar: readBoolean(raw.statusBar, true),
    ignoreBots: readBoolean(raw.ignoreBots, false),
    notificationsEnabled: readBoolean(raw.notificationsEnabled, true),
    notifyEnabled: readBoolean(raw.notifyEnabled, false),
    notifyEvents: readNewsKinds(raw.notifyEvents),
  }
}
