import type { SectionId } from '../model/settings.ts'

export function sectionTitle(id: SectionId, staleDays: number): string {
  switch (id) {
    case 'mine':
      return 'My pull requests'
    case 'review':
      return 'Waiting for my review'
    case 'waiting':
      return 'Waiting on others'
    case 'drafts':
      return 'Drafts'
    case 'old':
      return `No updates for ${staleDays}+ days`
  }
}
