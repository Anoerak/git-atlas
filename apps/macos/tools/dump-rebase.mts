// node dump-rebase.mts
// What the Git Atlas extension's own rebase code makes of fixed commits and edits: the order, the steps git would replay, the group
// summary, the reason a plan cannot start and the todo text. The Swift tests read the scenarios from here, apply the same edits to
// their own plan and compare. GIT_ATLAS_EXTENSION points at the extension folder (default: the git-atlas folder next to this project).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const load = (file: string) => import(pathToFileURL(join(extension, file)).href)
const { newPlan, setAction, setMessage, moveRow, indexCommits, isEdited } = await load('src/core/rebase/plan.ts')
const { buildRows } = await load('src/core/rebase/rows.ts')
const { summaryTags, headline } = await load('src/core/rebase/text.ts')
const { planSteps, validate, summarize, groups } = await load('src/core/rebase/groups.ts')
const { buildTodo } = await load('src/core/rebase/todo.ts')

const commit = (hash: string, subject: string, kind = 'pick', body = '') => ({
  hash, subject, body, authorName: 'Ada', authorEmail: 'ada@example.com', authorTime: 1, avatar: '', kind, pushed: false, files: 1, additions: 1, deletions: 0, badges: [],
})
// Newest first.
const commits = [
  commit('c6c6c6c', 'fixup! Add limiter'),
  commit('c5c5c5c', 'Tidy the tests'),
  commit('c4c4c4c', 'squash! Add rate table'),
  commit('c3c3c3c', 'Merge branch x', 'merge'),
  commit('c2c2c2c', 'Add rate table', 'pick', 'Longer text\nover two lines'),
  commit('c1c1c1c', 'Add limiter'),
  commit('c0c0c0c', 'Already on the base', 'upstream'),
]

type Op = ['action', string, string] | ['message', string, string | null] | ['move', string, string | null]
const scenarios: { name: string; autoSquash: boolean; dir: string; ops: Op[] }[] = [
  { name: 'plain', autoSquash: false, dir: '/tmp/atlas', ops: [] },
  { name: 'autosquash', autoSquash: true, dir: '/tmp/atlas', ops: [] },
  { name: 'squash with a message', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c2c2c2c', 'squash'], ['message', 'c1c1c1c', 'Limiter and table\n\nBoth in one']] },
  { name: 'squash without a message', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c2c2c2c', 'squash']] },
  { name: 'fixup', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c2c2c2c', 'fixup']] },
  { name: 'drop and edit', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c5c5c5c', 'drop'], ['action', 'c4c4c4c', 'edit']] },
  { name: 'reword', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c6c6c6c', 'reword'], ['message', 'c6c6c6c', 'Fix the limiter\n\nWith a body']] },
  { name: 'reword to the same text', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c1c1c1c', 'reword'], ['message', 'c1c1c1c', 'Add limiter']] },
  { name: 'message taken back', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c1c1c1c', 'reword'], ['message', 'c1c1c1c', 'Other'], ['message', 'c1c1c1c', '  ']] },
  { name: 'oldest melts', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c1c1c1c', 'squash']] },
  { name: 'everything dropped', autoSquash: false, dir: '/tmp/atlas', ops: [['action', 'c1c1c1c', 'drop'], ['action', 'c2c2c2c', 'drop'], ['action', 'c4c4c4c', 'drop'], ['action', 'c5c5c5c', 'drop'], ['action', 'c6c6c6c', 'drop']] },
  { name: 'moves', autoSquash: false, dir: '/tmp/atlas', ops: [['move', 'c1c1c1c', 'c5c5c5c'], ['move', 'c6c6c6c', null], ['move', 'c2c2c2c', 'c2c2c2c'], ['move', 'c2c2c2c', 'nope']] },
  { name: 'quoted folder', autoSquash: false, dir: "/tmp/it's here", ops: [['action', 'c2c2c2c', 'squash'], ['message', 'c1c1c1c', "It's two commits"]] },
]

const index = indexCommits(commits)
const run = (scenario: (typeof scenarios)[number]) => {
  let plan = newPlan(commits, scenario.autoSquash)
  for (const [kind, hash, value] of scenario.ops) {
    if (kind === 'action') plan = setAction(plan, hash, value)
    else if (kind === 'message') plan = setMessage(plan, hash, value)
    else plan = moveRow(plan, hash, value)
  }
  const steps = planSteps(plan, index)
  const todo = buildTodo(steps, { dir: scenario.dir, git: '/usr/bin/git' })
  return {
    order: plan.order,
    actions: plan.actions,
    messages: plan.messages,
    steps,
    groups: groups(plan, index),
    problem: validate(plan, index),
    summary: summarize(plan, index),
    todo,
    rows: buildRows(plan, index, null, 'main'),
    headline: headline(summarize(plan, index)),
    tags: summaryTags({ summary: summarize(plan, index), check: null, checking: false, steps, index, pushed: 0, upstream: null, edited: isEdited(plan, newPlan(commits, scenario.autoSquash)) }),
  }
}
console.log(JSON.stringify({ commits, scenarios: scenarios.map((scenario) => ({ ...scenario, result: run(scenario) })) }))
