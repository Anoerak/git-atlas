const CHECKS_TEXT: Record<string, string> = {
  failure: 'checks failing',
  pending: 'checks running',
  success: 'checks passing',
  none: 'no checks',
}

const REVIEW_TEXT: Record<string, string> = {
  approved: 'approved',
  changesRequested: 'changes requested',
  required: 'review required',
  none: 'no review yet',
}

export function checksText(checks: string): string {
  return CHECKS_TEXT[checks] ?? checks
}

export function reviewText(review: string): string {
  return REVIEW_TEXT[review] ?? review
}
