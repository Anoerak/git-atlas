import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { rowTime, shortDate } from '../src/core/format/time.ts'
import { DEFAULT_PREFS } from '../src/core/model/repo.ts'
import { DEFAULT_SETTINGS, GRAPH_COLUMNS, hiddenColumns } from '../src/core/model/settings.ts'
import type { SettingKey } from '../src/core/model/settings.ts'
import { SETTING_SECTIONS, visibleRows } from '../src/core/settings/catalog.ts'
import { normalizeSettings, parseColumns, sanitizeChange } from '../src/core/settings/normalize.ts'
import { AUTOFETCH_PERIOD, FOLD_BELOW, PAGE_SIZE, clampTo, stepBy } from '../src/core/settings/ranges.ts'
import { SETTING_LOCATIONS } from '../src/host/settings/setting-keys.ts'

test('empty or wrongly typed values fall back to the defaults', () => {
  assert.deepEqual(normalizeSettings({}), DEFAULT_SETTINGS)
  assert.deepEqual(normalizeSettings({ pageSize: 'many', gravatar: 'yes', dates: 'soon', columns: 'author', autofetchPeriod: NaN }), DEFAULT_SETTINGS)
})

test('automatic fetch accepts true and all', () => {
  assert.equal(normalizeSettings({ autofetch: 'all' }).autofetch, true)
  assert.equal(normalizeSettings({ autofetch: true }).autofetch, true)
  assert.equal(normalizeSettings({ autofetch: false }).autofetch, false)
  assert.equal(normalizeSettings({ autofetch: 'maybe' }).autofetch, false)
})

test('columns come back in table order without unknown names or repeats', () => {
  assert.deepEqual(parseColumns(['hash', 'author', 'colour', 'author']), ['author', 'hash'])
  assert.deepEqual(parseColumns([]), [])
  assert.deepEqual(parseColumns(undefined), [...GRAPH_COLUMNS])
  assert.equal(hiddenColumns(['author', 'hash']), 'date')
  assert.equal(hiddenColumns([]), 'author date hash')
  assert.equal(hiddenColumns([...GRAPH_COLUMNS]), '')
})

test('numbers are kept inside their limits and stepped by their step', () => {
  assert.equal(clampTo(PAGE_SIZE, 10), 50)
  assert.equal(clampTo(PAGE_SIZE, 9000), 5000)
  assert.equal(clampTo(PAGE_SIZE, 120.4), 120)
  assert.equal(stepBy(PAGE_SIZE, 500, 1), 550)
  assert.equal(stepBy(PAGE_SIZE, 50, -1), 50)
  assert.equal(stepBy(FOLD_BELOW, 3000, 1), 3000)
  assert.equal(sanitizeChange({ key: 'autofetchPeriod', value: 2 }).value, AUTOFETCH_PERIOD.min)
  assert.deepEqual(sanitizeChange({ key: 'columns', value: ['hash', 'date'] }).value, ['date', 'hash'])
})

test('every option has a row in the panel, once', () => {
  const ids = SETTING_SECTIONS.flatMap((section) => section.rows.map((row) => row.id as string))
  assert.equal(new Set(ids).size, ids.length)
  for (const key of Object.keys(DEFAULT_SETTINGS)) assert.ok(ids.includes(key), `${key} has no row`)
  for (const section of SETTING_SECTIONS) {
    for (const row of section.rows) if (row.enabledWhen) assert.ok(ids.includes(row.enabledWhen.row), `${row.id} depends on a missing row`)
  }
})

test('rows that belong to one layout or need several repositories are filtered', () => {
  const ids = (wide: boolean, several: boolean) => SETTING_SECTIONS.flatMap((section) => visibleRows(section, wide, several).map((row) => row.id))
  assert.ok(ids(true, false).includes('columns'))
  assert.ok(!ids(false, false).includes('columns'))
  assert.ok(!ids(false, false).includes('branchList'))
  assert.ok(!ids(true, false).includes('startRepo'))
  assert.ok(ids(false, true).includes('startRepo'))
})

test('the Git Atlas settings in package.json match the defaults and limits the code uses', () => {
  const manifest = JSON.parse(readFileSync(join(import.meta.dirname, '..', 'package.json'), 'utf8')) as {
    contributes: { configuration: { properties: Record<string, { default: unknown; minimum?: number; maximum?: number }> } }
  }
  const properties = manifest.contributes.configuration.properties
  for (const key of Object.keys(SETTING_LOCATIONS) as SettingKey[]) {
    const { section, name, owned } = SETTING_LOCATIONS[key]
    if (!owned) continue
    const declared = properties[`${section}.${name}`]
    assert.ok(declared, `${section}.${name} is not in package.json`)
    assert.deepEqual(declared.default, DEFAULT_SETTINGS[key], `${key} default`)
  }
  const pageSize = properties['gitAtlas.graph.pageSize']
  assert.equal(pageSize?.minimum, PAGE_SIZE.min)
  assert.equal(pageSize?.maximum, PAGE_SIZE.max)
  assert.equal(Object.keys(properties).filter((name) => name.startsWith('gitAtlas.')).length, Object.values(SETTING_LOCATIONS).filter((entry) => entry.owned).length)
})

test('the branch list folds below 1000 pixels by default', () => {
  assert.equal(DEFAULT_PREFS.refsFoldBelow, 1000)
  assert.equal(DEFAULT_PREFS.startRepo, null)
})

test('an absolute date shows the time this year and the year before that', () => {
  const noon = (year: number) => new Date(year, 11, 15, 18, 51).getTime() / 1000
  const now = new Date(2026, 11, 20).getTime()
  assert.equal(shortDate(noon(2026), now, 'en-US'), 'Dec 15, 06:51 PM')
  assert.equal(shortDate(noon(2025), now, 'en-US'), 'Dec 15, 2025')
  assert.equal(rowTime(noon(2026), now, 'absolute', 'short'), shortDate(noon(2026), now))
  assert.match(rowTime(noon(2026), now, 'relative', 'short'), /ago$/)
})

test('the pull request options are cleaned the way the page and the host both rely on', () => {
  const settings = normalizeSettings({
    prRepos: [' lumen-labs/harbor-api ', '', 7, 'lumen-labs/pixel-forge'],
    prHost: '  https://github.example.com  ',
    prSections: ['review', 'nonsense', 'mine', 'review'],
    prStale: 0,
    prRefresh: -3,
    prAuthor: 'sometimes',
    prBots: 'yes',
  })
  assert.deepEqual(settings.prRepos, ['lumen-labs/harbor-api', 'lumen-labs/pixel-forge'])
  assert.equal(settings.prHost, 'https://github.example.com')
  assert.deepEqual(settings.prSections, ['review', 'mine'])
  assert.equal(settings.prStale, 1)
  assert.equal(settings.prRefresh, 0)
  assert.equal(settings.prAuthor, 'review')
  assert.equal(settings.prBots, false)
})

test('a change to a pull request number is held inside its range, and the host is trimmed', () => {
  assert.deepEqual(sanitizeChange({ key: 'prStale', value: 9999 }), { key: 'prStale', value: 365 })
  assert.deepEqual(sanitizeChange({ key: 'prRefresh', value: -4 }), { key: 'prRefresh', value: 0 })
  assert.deepEqual(sanitizeChange({ key: 'prRefresh', value: 2.6 }), { key: 'prRefresh', value: 3 })
  assert.deepEqual(sanitizeChange({ key: 'prHost', value: '  github.com ' }), { key: 'prHost', value: 'github.com' })
})
