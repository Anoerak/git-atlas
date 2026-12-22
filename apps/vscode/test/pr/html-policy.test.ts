import assert from 'node:assert/strict'
import { test } from 'node:test'
import { DROPPED_TAGS, KEPT_TAGS, keepAttributes, safeLink, safePicture } from '../../src/core/pr/view/html-policy.ts'

test('only web addresses survive as links, and a relative address means nothing', () => {
  assert.equal(safeLink('https://github.com/a/b/pull/1#issuecomment-2'), 'https://github.com/a/b/pull/1#issuecomment-2')
  assert.equal(safeLink('http://example.com'), 'http://example.com/')
  for (const bad of ['javascript:alert(1)', ' JaVaScRiPt:alert(1)', 'data:text/html,<b>x</b>', 'file:///etc/passwd', 'vscode://x/y', 'mailto:a@b.c', '/relative', '#frag', '', 'not a url']) {
    assert.equal(safeLink(bad), undefined, bad)
  }
})

test('pictures are https only', () => {
  assert.equal(safePicture('https://camo.githubusercontent.com/abc'), 'https://camo.githubusercontent.com/abc')
  for (const bad of ['http://example.com/a.png', 'data:image/svg+xml,<svg onload=alert(1)>', 'javascript:alert(1)', '//example.com/a.png', '']) {
    assert.equal(safePicture(bad), undefined, bad)
  }
})

test('a link keeps its address and title and gets no way to reach the page that opened it', () => {
  assert.deepEqual(keepAttributes('a', { href: 'https://x.test/a', title: 'T', onclick: 'steal()', style: 'x', target: '_self', class: 'c' }), { href: 'https://x.test/a', rel: 'noopener noreferrer', title: 'T' })
  assert.deepEqual(keepAttributes('a', { href: 'javascript:alert(1)', onclick: 'x()' }), {})
})

test('a picture keeps its source, text and numeric size, and loses everything else', () => {
  assert.deepEqual(keepAttributes('img', { src: 'https://x.test/a.png', alt: 'a', width: '120', height: '12px', onerror: 'x()', srcset: 'y' }), {
    src: 'https://x.test/a.png', referrerpolicy: 'no-referrer', alt: 'a', width: '120',
  })
  assert.deepEqual(keepAttributes('img', { src: 'http://x.test/a.png', onerror: 'x()' }), {})
})

test('an input is only a checkbox that cannot be changed', () => {
  assert.deepEqual(keepAttributes('input', { type: 'checkbox', checked: '', class: 'task-list-item-checkbox', onfocus: 'x()' }), { type: 'checkbox', disabled: '', checked: '' })
  assert.deepEqual(keepAttributes('input', { type: 'text', value: 'x' }), {})
})

test('table cells, numbered lists and details keep only their layout attributes', () => {
  assert.deepEqual(keepAttributes('td', { align: 'right', colspan: '2', rowspan: 'x', style: 'a' }), { align: 'right', colspan: '2' })
  assert.deepEqual(keepAttributes('ol', { start: '3', style: 'a' }), { start: '3' })
  assert.deepEqual(keepAttributes('details', { open: '', ontoggle: 'x()' }), { open: '' })
  assert.deepEqual(keepAttributes('p', { id: 'x', class: 'y', style: 'z', onclick: 'x()' }), {})
})

test('nothing that can run, load a frame or collect input is on the list of tags to keep', () => {
  for (const tag of ['script', 'style', 'iframe', 'object', 'embed', 'form', 'svg', 'math', 'link', 'meta', 'base', 'button', 'textarea', 'video']) {
    assert.equal(KEPT_TAGS.has(tag), false, tag)
    assert.equal(DROPPED_TAGS.has(tag), true, tag)
  }
})
