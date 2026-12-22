import { WIDE_BREAKPOINT } from '../constants.ts'
import { update } from '../state/store.ts'

export function watchMode(): void {
  const apply = () => {
    const width = document.documentElement.clientWidth
    update({ mode: width >= WIDE_BREAKPOINT ? 'wide' : 'sidebar', width })
  }
  new ResizeObserver(apply).observe(document.documentElement)
  apply()
}
