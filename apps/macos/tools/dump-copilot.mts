// node dump-copilot.mts
// What the Git Atlas extension's own Copilot code does on fixed input: the prompt, the patch split and fit, the reply cleaner, the files
// that are left out and the wording for them. The Swift tests read the cases from here and compare.
// GIT_ATLAS_EXTENSION points at the extension folder (default: the git-atlas folder next to this project).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const load = (file: string) => import(pathToFileURL(join(extension, file)).href)
const { buildCommitPrompt, cleanMessage, fitPatches, splitPatch } = await load('src/core/copilot/prompt.ts')
const { leftOutReason, leftOutText } = await load('src/core/copilot/left-out.ts')

const diff = [
  'diff --git a/src/a.ts b/src/a.ts\nindex 111..222 100644\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -1,2 +1,3 @@\n line\n+added\n',
  'diff --git a/src/b.ts b/src/b.ts\nnew file mode 100644\n--- /dev/null\n+++ b/src/b.ts\n@@ -0,0 +1 @@\n+' + 'x'.repeat(80) + '\n',
  'diff --git a/docs/Ünï.md b/docs/Ünï.md\n--- a/docs/Ünï.md\n+++ b/docs/Ünï.md\n@@ -1 +1 @@\n-old\n+new 😀 text\r\n',
].join('')
const patches = splitPatch(diff)
const fits = [[48000, 6000], [140, 60], [60, 40], [10, 5]].map(([budget, perFile]) => ({ budget, perFile, result: fitPatches(patches, budget, perFile) }))
const input = (over: Record<string, unknown>) => ({ branch: 'feature/limiter', recent: ['Fix the table', 'Add limiter (#12)'], files: ['M src/a.ts', 'A src/b.ts'], patches: fits[0]!.result, amending: null, ...over })
const prompts = [
  input({}),
  input({ branch: null, recent: [] }),
  input({ amending: 'Old message\n\nWith a body' }),
  input({ patches: { ...fits[2]!.result, omitted: 1 }, files: ['M src/a.ts', 'M package-lock.json (changes not shown)'] }),
  input({ patches: { ...fits[1]!.result, omitted: 2 } }),
].map((value) => ({ input: value, prompt: buildCommitPrompt(value) }))
const replies = [
  'Add the limiter', 'Add the limiter\n', '```\nAdd the limiter\n\nWith a body\n```', '```text\nAdd the limiter\n```', 'Commit message: Add the limiter',
  'MESSAGE:   Fix it', '"Add the limiter"', "'quoted'", '`code`', '"two\nlines"', 'Line one  \r\n\r\n\r\n\r\nLine two\t\n', '  \n  Spaced out  \n', '```\nunclosed', 'Add "x" support',
  'Message: "Add the limiter"', '```js\nconst a = 1\n```\n', '', '"', '""',
]
const paths = ['package-lock.json', 'sub/yarn.lock', 'Cargo.lock', 'go.sum', 'app.min.js', 'styles.min.css', 'bundle.js.map', '.env', 'config/.env.local', '.env.example', 'id_rsa', 'keys/server.pem', 'a/b/credentials.json', '.npmrc', 'secrets.yml', 'src/main.ts', 'README.md', 'composer.lock', 'Pipfile.lock', 'poetry.lock', '.NPMRC']
const reasonSets = [[], ['lock'], ['minified'], ['secret'], ['lock', 'secret'], ['minified', 'secret', 'lock']]

console.log(JSON.stringify({
  diff,
  split: patches,
  fits,
  prompts,
  replies: replies.map((reply) => ({ reply, clean: cleanMessage(reply) })),
  paths: paths.map((path) => ({ path, reason: leftOutReason(path) })),
  texts: reasonSets.map((reasons) => ({ reasons, text: leftOutText(reasons) })),
}))
