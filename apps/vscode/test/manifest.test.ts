import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { WALKTHROUGH_ID } from '../src/core/walkthrough.ts'

interface Step { id: string; description: string; media: { image: string; altText: string } }
interface Manifest {
  publisher: string
  name: string
  displayName: string
  homepage: string
  repository: { type: string; url: string; directory: string }
  bugs: { url: string }
  scripts: { package: string }
  contributes: { commands: { command: string }[]; walkthroughs: { id: string; steps: Step[] }[] }
}

const ROOT = join(import.meta.dirname, '..')
const manifest = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8')) as Manifest
const [walkthrough] = manifest.contributes.walkthroughs
if (!walkthrough) throw new Error('package.json declares no walkthrough')

test('the walkthrough id the open command uses is the one package.json declares', () => {
  assert.equal(WALKTHROUGH_ID, `${manifest.publisher}.${manifest.name}#${walkthrough.id}`)
})

test('every walkthrough image exists, is shipped, and has alt text', () => {
  const ignore = readFileSync(join(ROOT, '.vscodeignore'), 'utf8').split('\n')
  for (const { id, media } of walkthrough.steps) {
    assert.ok(existsSync(join(ROOT, media.image)), `${id}: ${media.image} is missing`)
    assert.ok(media.altText.length > 10, `${id}: alt text`)
    assert.ok(!ignore.some((line) => line.trim() && media.image.startsWith(line.trim().replace('**', ''))), `${id}: ${media.image} is in .vscodeignore`)
  }
})

test('every command link in a walkthrough step is a command the extension contributes', () => {
  const known = new Set(manifest.contributes.commands.map((entry) => entry.command))
  for (const { id, description } of walkthrough.steps) {
    for (const match of description.matchAll(/\(command:([\w.]+)\)/g)) assert.ok(known.has(match[1] ?? ''), `${id}: ${match[1]} is not contributed`)
  }
})

test('walkthrough step ids are unique', () => {
  const ids = walkthrough.steps.map((step) => step.id)
  assert.equal(new Set(ids).size, ids.length)
})

test('the manifest names the publisher and the repository the stores read', () => {
  assert.equal(manifest.publisher, 'anoerak')
  assert.deepEqual(manifest.repository, { type: 'git', url: 'https://github.com/Anoerak/git-atlas.git', directory: 'apps/vscode' })
  assert.equal(manifest.bugs.url, 'https://github.com/Anoerak/git-atlas/issues')
  assert.equal(manifest.homepage, 'https://github.com/Anoerak/git-atlas')
})

test('the package script does not allow a missing repository or leave relative links alone', () => {
  assert.doesNotMatch(manifest.scripts.package, /--allow-missing-repository|--no-rewrite-relative-links/)
})

test('the manifest keeps its package name and the name people see', () => {
  assert.equal(manifest.name, 'git-atlas-vscode')
  assert.equal(manifest.displayName, 'Git Atlas for VS Code')
})
