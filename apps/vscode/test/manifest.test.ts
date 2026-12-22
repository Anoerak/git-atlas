import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { WALKTHROUGH_ID } from '../src/core/walkthrough.ts'

interface Step { id: string; description: string; media: { image: string; altText: string } }
interface Manifest {
  publisher: string
  name: string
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
