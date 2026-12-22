import assert from 'node:assert/strict'
import { test } from 'node:test'
import { leftOutReason, leftOutText } from '../src/core/copilot/left-out.ts'
import { buildCommitPrompt, cleanMessage, fitPatches, splitPatch } from '../src/core/copilot/prompt.ts'

const PATCH = `diff --git a/src/a.ts b/src/a.ts
index 111..222 100644
--- a/src/a.ts
+++ b/src/a.ts
@@ -1 +1 @@
-one
+two
diff --git a/src/b.ts b/src/b.ts
new file mode 100644
--- /dev/null
+++ b/src/b.ts
@@ -0,0 +1 @@
+three
`

test('leftOutReason: lock files, minified files and files that may hold secrets stay out', () => {
  for (const path of ['package-lock.json', 'web/yarn.lock', 'Cargo.lock', 'go.sum', 'a.lock', 'dist/app.min.js', 'app.js.map']) assert.notEqual(leftOutReason(path), null, path)
  for (const path of ['.env', 'config/.env.production', 'deploy/server.pem', 'keys/id_ed25519', 'id_rsa.pub', '.npmrc', 'secrets.json', 'aws/credentials']) assert.equal(leftOutReason(path), 'secret', path)
  for (const path of ['src/index.ts', 'README.md', '.env.example', 'config/.env.sample', 'docs/secrets-policy.md', 'src/keyboard.ts', 'monkey.ts']) assert.equal(leftOutReason(path), null, path)
})

test('leftOutText: says what was left out in words', () => {
  assert.equal(leftOutText(['lock']), 'lock files and minified files')
  assert.equal(leftOutText(['secret']), 'files that may hold secrets')
  assert.equal(leftOutText(['lock', 'secret']), 'lock files, minified files and files that may hold secrets')
})

test('splitPatch: one entry per file, with its header line', () => {
  const parts = splitPatch(PATCH)
  assert.deepEqual(parts.map((part) => part.header), ['a/src/a.ts b/src/a.ts', 'a/src/b.ts b/src/b.ts'])
  assert.ok(parts[0]!.patch.startsWith('diff --git a/src/a.ts'))
  assert.ok(parts[1]!.patch.endsWith('+three'))
  assert.deepEqual(splitPatch(''), [])
})

test('fitPatches: keeps whole files within the budget and counts the rest', () => {
  const parts = splitPatch(PATCH)
  const all = fitPatches(parts)
  assert.deepEqual({ shown: all.shown, omitted: all.omitted }, { shown: 2, omitted: 0 })
  const tight = fitPatches(parts, parts[0]!.patch.length + 5)
  assert.deepEqual({ shown: tight.shown, omitted: tight.omitted }, { shown: 1, omitted: 1 })
  assert.ok(!tight.text.includes('src/b.ts'))
})

test('fitPatches: always shows the first file, cut when it is longer than the per file limit', () => {
  const long = [{ header: 'a b', patch: `diff --git a b\n${'x'.repeat(500)}` }]
  const fitted = fitPatches(long, 100, 200)
  assert.equal(fitted.shown, 1)
  assert.match(fitted.text, /more characters of this file are not shown/)
})

test('buildCommitPrompt: carries the rules, the branch, the recent subjects, the files and the diff', () => {
  const prompt = buildCommitPrompt({ branch: 'feature/x', recent: ['feat: add x', 'fix: y'], files: ['M src/a.ts', 'A src/b.ts'], patches: fitPatches(splitPatch(PATCH)), amending: null })
  assert.match(prompt, /commit message only/)
  assert.match(prompt, /Branch: feature\/x/)
  assert.match(prompt, /- feat: add x/)
  assert.match(prompt, /Files \(2\):\nM src\/a.ts\nA src\/b.ts/)
  assert.match(prompt, /Diff:\ndiff --git a\/src\/a.ts/)
  assert.ok(!prompt.includes('being amended'))
})

test('buildCommitPrompt: says when files did not fit and when the commit is being amended', () => {
  const prompt = buildCommitPrompt({ branch: null, recent: [], files: ['M a'], patches: { text: 'diff', shown: 1, omitted: 3 }, amending: 'Old message' })
  assert.match(prompt, /3 more files are not shown/)
  assert.match(prompt, /being amended plus anything newly staged\. Its current message is:\nOld message/)
  assert.ok(!prompt.includes('Branch:'))
  assert.ok(!prompt.includes('Recent commit subjects'))
})

test('cleanMessage: strips fences, labels and wrapping quotes, and tidies the spacing', () => {
  assert.equal(cleanMessage('Add retry\n\nWhy it matters.'), 'Add retry\n\nWhy it matters.')
  assert.equal(cleanMessage('```\nAdd retry\n\nBody\n```'), 'Add retry\n\nBody')
  assert.equal(cleanMessage('```text\nAdd retry\n```'), 'Add retry')
  assert.equal(cleanMessage('Commit message: Add retry'), 'Add retry')
  assert.equal(cleanMessage('"Add retry"'), 'Add retry')
  assert.equal(cleanMessage('`Add retry`'), 'Add retry')
  assert.equal(cleanMessage('Add retry   \r\n\r\n\r\n\r\nBody  \n'), 'Add retry\n\nBody')
  assert.equal(cleanMessage('  \n'), '')
  assert.equal(cleanMessage('"Quoted" in the middle stays'), '"Quoted" in the middle stays')
})
