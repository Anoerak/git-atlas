import type { ActionResult } from '../../core/protocol/actions.ts'
import { askText, confirm, pickOne } from '../ui/prompts.ts'
import { CANCELLED, DONE } from './context.ts'
import type { ActionContext } from './context.ts'

async function tagNameError(ctx: ActionContext, name: string): Promise<string | null> {
  if (name.trim() === '') return 'Enter a name.'
  const valid = await ctx.repo.git.probe(['check-ref-format', `refs/tags/${name}`])
  return valid === null ? `"${name}" is not a valid tag name.` : null
}

export async function createTag(ctx: ActionContext, at: string): Promise<ActionResult> {
  const name = await askText({ prompt: 'Name of the new tag', validate: (value) => tagNameError(ctx, value) })
  if (!name) return CANCELLED
  const annotated = await pickOne(
    [
      { label: 'Lightweight', description: 'Just a name pointing at the commit', value: false },
      { label: 'Annotated', description: 'Keeps a message, author and date', value: true },
    ],
    'Kind of tag',
  )
  if (annotated === undefined) return CANCELLED
  if (!annotated) {
    await ctx.repo.git.run(['tag', name.trim(), at])
    return DONE
  }
  const message = await askText({ prompt: `Message for tag ${name.trim()}`, validate: (value) => (value.trim() === '' ? 'Enter a message.' : null) })
  if (!message) return CANCELLED
  await ctx.repo.git.run(['tag', '-a', name.trim(), '-m', message, at])
  return DONE
}

export async function deleteTag(ctx: ActionContext, name: string): Promise<ActionResult> {
  if (!(await confirm(`Delete tag ${name}?`, 'Delete', 'Only the local tag is deleted. A copy on a remote stays there.'))) return CANCELLED
  await ctx.repo.git.run(['tag', '-d', name])
  return DONE
}
