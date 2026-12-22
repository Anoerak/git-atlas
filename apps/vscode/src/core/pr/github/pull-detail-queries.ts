// Two reads apart, so a field a GitHub Enterprise server does not know breaks the page it belongs to and not the other one.
// Checked against github.com on a public pull request; the field names are GitHub's GraphQL schema.

export const DETAIL_QUERY = `
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      number title url state isDraft createdAt updatedAt headRefName baseRefName additions deletions changedFiles reviewDecision mergeable
      author { login }
      files(first: 100) { nodes { path additions deletions changeType } pageInfo { hasNextPage endCursor } }
      reviewRequests(first: 10) { nodes { requestedReviewer { __typename ... on User { login name } ... on Team { name } } } }
      latestReviews(first: 20) { nodes { state author { login } } }
      commits(last: 1) { nodes { commit { statusCheckRollup { contexts(first: 100) { nodes {
        __typename
        ... on CheckRun { name status conclusion startedAt completedAt detailsUrl }
        ... on StatusContext { context state createdAt targetUrl }
      } } } } } }
    }
  }
}`

// The pages after the first, which carry nothing but files.
export const MORE_FILES_QUERY = `
query ($owner: String!, $name: String!, $number: Int!, $after: String!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      files(first: 100, after: $after) { nodes { path additions deletions changeType } pageInfo { hasNextPage endCursor } }
    }
  }
}`

export const CONVERSATION_QUERY = `
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      number title url state isDraft createdAt mergedAt closedAt headRefName baseRefName mergeStateStatus bodyHTML
      author { login avatarUrl(size: 64) }
      mergedBy { login }
      commitCount: commits { totalCount }
    firstCommits: commits(first: 3) { nodes { commit { abbreviatedOid } } }
      labels(first: 20) { nodes { name color } }
      assignees(first: 10) { nodes { login } }
      comments(first: 50) { totalCount nodes { id bodyHTML createdAt url authorAssociation author { login avatarUrl(size: 64) } } }
      reviews(first: 50) { totalCount nodes { id state bodyHTML submittedAt url author { login avatarUrl(size: 64) } } }
      reviewThreads(first: 30) { totalCount nodes { id isResolved isOutdated path line
        comments(first: 20) { nodes { id bodyHTML createdAt url diffHunk authorAssociation pullRequestReview { id } author { login avatarUrl(size: 64) } } } } }
    }
  }
}`
