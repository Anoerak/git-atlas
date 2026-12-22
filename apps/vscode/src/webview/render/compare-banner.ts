import { bannerText } from '../../core/merge/text.ts'
import type { MergePreviewData } from '../../core/model/merge.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'

// The line above the commit lists of Compare: would merging the compared branch into the base conflict.
export function createBanner(preview: MergePreviewData | null): HTMLElement | null {
  const content = preview ? bannerText(preview) : null
  if (!preview || !content) return null
  const banner = cloneTemplate('t-banner')
  banner.classList.add(`ui-banner--${content.tone}`)
  setIcon(banner.querySelector('.ui-icon')!, content.tone === 'warn' ? 'warn' : 'check')
  slot(banner, 'title').textContent = content.title
  slot(banner, 'text').replaceChildren(
    ...content.text.map((part) => {
      if (typeof part === 'string') return part
      const bold = document.createElement('b')
      bold.textContent = part.bold
      return bold
    }),
  )
  const files = slot(banner, 'files')
  for (const path of preview.conflicts.slice(0, 5)) {
    const item = cloneTemplate('t-banner-file')
    item.querySelector('span')!.textContent = path
    files.append(item)
  }
  return banner
}
