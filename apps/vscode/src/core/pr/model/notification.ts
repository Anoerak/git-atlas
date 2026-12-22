export interface GithubNotification {
  id: string
  unread: boolean
  // GitHub's reason, such as review_requested, mention, assign or ci_activity.
  reason: string
  updatedAt: string
  title: string
  // Issue, PullRequest, CheckSuite, Commit, Release, Discussion, ...
  subjectType: string
  repo: string
  // Page in the browser for the thread.
  webUrl: string
  // Pull request or issue number; other kinds of thread have none.
  number: number | undefined
}
