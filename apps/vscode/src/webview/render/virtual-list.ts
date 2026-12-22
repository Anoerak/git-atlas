import { ROW_OVERSCAN } from '../constants.ts'

export interface VirtualListOptions {
  scroller: HTMLElement
  spacer: HTMLElement
  rowHeight: () => number
  count: () => number
  // Space under the last row, for the load-more footer.
  footerHeight: () => number
  create: (index: number) => HTMLElement
  fill: (element: HTMLElement, index: number) => void
}

export interface VirtualList {
  // Rebuilds the visible rows from scratch, after the data or the row height changed.
  reset(): void
  // Visits the rendered rows, to update their state classes.
  forEachRendered(visit: (element: HTMLElement, index: number) => void): void
  scrollToIndex(index: number): void
}

export function createVirtualList(options: VirtualListOptions): VirtualList {
  const { scroller, spacer } = options
  const rendered = new Map<number, HTMLElement>()
  let frame = 0

  function render(): void {
    frame = 0
    const height = options.rowHeight()
    const count = options.count()
    spacer.style.height = `${count * height + options.footerHeight()}px`
    const first = Math.max(0, Math.floor(scroller.scrollTop / height) - ROW_OVERSCAN)
    const last = Math.min(count - 1, Math.ceil((scroller.scrollTop + scroller.clientHeight) / height) + ROW_OVERSCAN)
    for (const [index, element] of rendered) {
      if (index >= first && index <= last) continue
      element.remove()
      rendered.delete(index)
    }
    for (let index = first; index <= last; index++) {
      if (rendered.has(index)) continue
      const element = options.create(index)
      element.style.top = `${index * height}px`
      options.fill(element, index)
      spacer.append(element)
      rendered.set(index, element)
    }
  }

  const schedule = () => {
    if (!frame) frame = requestAnimationFrame(render)
  }
  scroller.addEventListener('scroll', schedule, { passive: true })
  new ResizeObserver(schedule).observe(scroller)

  return {
    reset() {
      for (const element of rendered.values()) element.remove()
      rendered.clear()
      render()
    },
    forEachRendered(visit) {
      for (const [index, element] of rendered) visit(element, index)
    },
    scrollToIndex(index) {
      const height = options.rowHeight()
      const top = index * height
      if (top < scroller.scrollTop) scroller.scrollTop = top
      else if (top + height > scroller.scrollTop + scroller.clientHeight) scroller.scrollTop = top + height - scroller.clientHeight
    },
  }
}
