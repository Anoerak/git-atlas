// Runs fn over items with at most `limit` in flight; results keep input order.
// After the first failure no new work starts and that failure is rethrown.
export async function mapWithLimit<T, R>(
  items: readonly T[],
  limit: number,
  fn: (item: T) => Promise<R>,
): Promise<R[]> {
  const results = new Array<R>(items.length)
  let next = 0
  let failure: { error: unknown } | undefined

  async function worker(): Promise<void> {
    while (!failure && next < items.length) {
      const index = next
      next += 1
      try {
        results[index] = await fn(items[index] as T)
      } catch (error) {
        failure ??= { error }
      }
    }
  }

  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, worker))
  if (failure) throw failure.error
  return results
}
