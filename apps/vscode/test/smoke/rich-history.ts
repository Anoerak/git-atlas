import { createFixture } from './harness.ts'
import type { Fixture } from './harness.ts'

export interface RichHistory {
  fx: Fixture
  hashes: { root: string; feature: string; docs: string; merge: string; moved: string }
}

// main: root, docs (tag v1), merge of feature, then a rename that is not pushed.
// Extras that must not leak into the graph: a notes ref and a stash. Left uncommitted: one staged, one changed, one untracked file.
export function buildRichHistory(): RichHistory {
  const fx = createFixture()
  const head = () => fx.git('rev-parse', 'HEAD').trim()
  const root = head()
  fx.git('checkout', '-q', '-b', 'feature')
  const feature = fx.commit('feature.txt', 'feature\n', 'Add feature')
  fx.git('checkout', '-q', 'main')
  const docs = fx.commit('docs/guide.md', 'guide\n', 'Add docs')
  fx.git('tag', 'v1')
  fx.git('merge', '-q', '--no-ff', '-m', 'Merge branch feature', 'feature')
  const merge = head()
  fx.git('push', '-q', 'origin', 'main', 'feature')
  fx.git('mv', 'README.md', 'docs/README.md')
  fx.git('commit', '-q', '-m', 'Move readme')
  const moved = head()
  fx.git('notes', 'add', '-m', 'a note', moved)
  fx.write('docs/guide.md', 'guide\nstash edit\n')
  fx.git('stash', 'push', '-q', '-m', 'wip stash')
  fx.write('docs/guide.md', 'guide\nmore\n')
  fx.write('staged.txt', 'new\n')
  fx.git('add', '--', 'staged.txt')
  fx.write('ünï code.txt', 'x\n')
  return { fx, hashes: { root, feature, docs, merge, moved } }
}
